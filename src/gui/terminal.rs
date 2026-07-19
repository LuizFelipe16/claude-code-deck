use eframe::egui;
use egui::text::{LayoutJob, TextFormat};

use crate::embed::pty::EmbeddedSession;
use crate::gui::design;

mod input;
mod palette;
mod select;
#[cfg(test)]
mod tests;

pub(super) use input::paste_bytes;

const FONT_SIZE: f32 = 13.0;

/// Renders the embedded terminal and forwards input to it.
///
/// The vt100 screen is drawn as a colored monospace grid; the pty is resized
/// to the available area; egui key/text events are forwarded as terminal
/// bytes. While the child runs the window repaints continuously.
///
/// # Arguments
///
/// * `ui` - The egui ui for the central panel.
/// * `id` - Unique widget id for this terminal, keying focus, IME, and selection.
/// * `session` - The running embedded session.
/// * `scroll` - Scrollback offset in lines, updated as the user scrolls.
///
/// # Returns
///
/// `(close, rect)` — `close` is `true` when the user asked to close the
/// terminal (or the child exited); `rect` is the grid area, for pane chrome.
pub(super) fn render(
    ui: &mut egui::Ui,
    id: egui::Id,
    session: &mut EmbeddedSession,
    scroll: &mut usize,
) -> (bool, egui::Rect) {
    let running = session.is_running();
    let mut close = false;
    let font = egui::FontId::monospace(FONT_SIZE);
    let (char_w, line_h) = cell_size(ui, &font);
    let area = ui.available_size();
    let (rect, _) = ui.allocate_exact_size(area, egui::Sense::hover());
    let response = ui.interact(rect, id, egui::Sense::click_and_drag());
    if response.clicked() || response.drag_started() {
        response.request_focus();
    }
    let selection = select::track(ui, id, &response, rect, char_w, line_h);
    let focused = response.has_focus();
    if focused {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    tab: true,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                },
            )
        });
        let caret = egui::Rect::from_min_size(rect.min, egui::vec2(char_w, line_h));
        ui.ctx().output_mut(|o| {
            o.ime = Some(egui::output::IMEOutput {
                rect: caret,
                cursor_rect: caret,
            });
        });
    }
    let cols = ((rect.width() / char_w).floor() as u16).max(1);
    let rows = ((rect.height() / line_h).floor() as u16).max(1);
    let _ = session.resize(rows, cols);
    let (mouse_on, sgr) = mouse_mode(session);
    if running && response.hovered() {
        let delta = ui.input(|i| i.raw_scroll_delta.y);
        if delta.abs() >= 1.0 {
            let ticks = ((delta.abs() / line_h).ceil() as usize).clamp(1, 4);
            if mouse_on {
                input::forward_scroll(ui, session, rect, char_w, line_h, sgr);
            } else if delta > 0.0 {
                *scroll = (*scroll + ticks).min(5000);
            } else {
                *scroll = scroll.saturating_sub(ticks);
            }
        }
    }
    if running && focused {
        input::forward(ui, session);
    }
    if running && focused && typed_this_frame(ui) {
        *scroll = 0;
    }
    *scroll = draw_screen(ui, rect, session, font, *scroll, selection);
    if focused {
        select::copy(ui, session, selection, *scroll);
    }
    if running {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(500));
    } else {
        let dismiss =
            response.clicked() || (focused && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        close = close || dismiss;
    }
    (close, rect)
}

/// The stable egui id of a terminal pane, derived from its session key.
///
/// Each visible terminal needs a distinct id so focus, IME, and selection never
/// collide; the key (session id, or `new:<dir>`) is stable per session.
///
/// # Arguments
///
/// * `key` - The session's stable identity.
///
/// # Returns
///
/// The pane's [`egui::Id`].
pub(super) fn pane_id(key: &str) -> egui::Id {
    egui::Id::new(("claude-deck-terminal", key))
}

/// Measures one monospace cell as egui actually paints it.
///
/// The pty grid is sized from this, so it must match the rendered advance,
/// not the raw font metric: egui rounds each glyph to a whole physical pixel
/// at layout time, so on HiDPI displays `glyph_width` under-counts and the
/// grid spills past the box on the right and bottom. Laying out a known run
/// and dividing yields the true per-cell advance.
///
/// # Arguments
///
/// * `ui` - The egui ui, for font metrics.
/// * `font` - The monospace font the grid is drawn in.
///
/// # Returns
///
/// `(cell_width, line_height)` in points, each at least 1.0.
fn cell_size(ui: &egui::Ui, font: &egui::FontId) -> (f32, f32) {
    const SAMPLE: usize = 32;
    let galley =
        ui.fonts(|f| f.layout_no_wrap("M".repeat(SAMPLE), font.clone(), egui::Color32::WHITE));
    let size = galley.size();
    ((size.x / SAMPLE as f32).max(1.0), size.y.max(1.0))
}

/// Reports the session's mouse reporting mode and encoding.
///
/// # Arguments
///
/// * `session` - The session whose vt100 screen is inspected.
///
/// # Returns
///
/// `(enabled, sgr)` — whether the app requested mouse reporting and whether
/// it uses SGR encoding.
fn mouse_mode(session: &EmbeddedSession) -> (bool, bool) {
    let binding = session.parser();
    let parser = binding.lock().unwrap();
    let screen = parser.screen();
    (
        screen.mouse_protocol_mode() != vt100::MouseProtocolMode::None,
        screen.mouse_protocol_encoding() == vt100::MouseProtocolEncoding::Sgr,
    )
}

/// Reports whether the user typed (text or a key) this frame.
///
/// # Arguments
///
/// * `ui` - The egui ui whose input events are read.
///
/// # Returns
///
/// `true` when a text or key-press event occurred.
fn typed_this_frame(ui: &egui::Ui) -> bool {
    ui.input(|i| {
        i.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Text(_) | egui::Event::Key { pressed: true, .. }
            )
        })
    })
}

/// Paints the vt100 screen as a colored monospace block into `rect`.
///
/// The scrollback view is applied first; the actual (clamped) offset is
/// returned so the caller can keep its scroll state in range.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint with.
/// * `rect` - The region allocated for the terminal grid.
/// * `session` - The session whose screen is drawn.
/// * `font` - The monospace font id for the grid.
/// * `scroll` - Requested scrollback offset in lines.
/// * `selection` - The active text selection to highlight, if any.
///
/// # Returns
///
/// The clamped scrollback offset actually applied.
fn draw_screen(
    ui: &egui::Ui,
    rect: egui::Rect,
    session: &EmbeddedSession,
    font: egui::FontId,
    scroll: usize,
    selection: Option<select::Selection>,
) -> usize {
    let binding = session.parser();
    let mut parser = binding.lock().unwrap();
    parser.screen_mut().set_scrollback(scroll);
    let applied = parser.screen().scrollback();
    let screen = parser.screen();
    let (rows, cols) = screen.size();
    let (cur_row, cur_col) = screen.cursor_position();
    let mut job = LayoutJob::default();
    for row in 0..rows {
        for col in 0..cols {
            let cell = screen.cell(row, col);
            let text = cell.map(|c| c.contents()).filter(|s| !s.is_empty());
            let glyph = text.unwrap_or(" ");
            let on_cursor = applied == 0 && row == cur_row && col == cur_col;
            let (fg, bg) = palette::cell_colors(cell, on_cursor);
            let selected = selection.is_some_and(|s| s.contains(row as usize, col as usize));
            let mut format = TextFormat::simple(font.clone(), fg);
            format.background = if selected { design::ACCENT_DIM } else { bg };
            job.append(glyph, 0.0, format);
        }
        job.append(
            "\n",
            0.0,
            TextFormat::simple(font.clone(), egui::Color32::GRAY),
        );
    }
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, design::TERM_HEADER);
    let galley = ui.fonts(|f| f.layout_job(job));
    painter.galley(rect.min, galley, egui::Color32::from_gray(220));
    applied
}
