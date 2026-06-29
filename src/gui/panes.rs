use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Vec2};

use crate::gui::{DeckApp, design, embedding, terminal};

/// Renders the open terminal panes as resizable columns and forwards input.
///
/// One pane fills the central area; two panes split it into a left column with
/// a draggable divider and the remaining right column. Each pane is an
/// independent terminal keyed by its session: clicking a pane gives it the
/// keyboard, and a close gesture (← / Ctrl-], or the top-bar Close button)
/// closes the focused pane.
///
/// # Arguments
///
/// * `ui` - The egui ui for the central panel.
/// * `app` - The application state to read and mutate.
pub(super) fn render(ui: &mut egui::Ui, app: &mut DeckApp) {
    let keys = app.panes.clone();
    let close_button = std::mem::take(&mut app.request_close_embed);
    let mut to_close: Option<String> = None;
    let last = keys.len().saturating_sub(1);
    for (i, key) in keys.iter().enumerate() {
        if i == last {
            // The final column fills the remaining width.
            if pane(ui, app, key) {
                to_close = Some(key.clone());
            }
        } else {
            // Each earlier column is a resizable left panel. `default_width`
            // applies only the first time this divider appears; egui then
            // remembers the user's dragged width. Default to an equal share of
            // the width still available to columns `i..=last`.
            let split = egui::Id::new(("claude-deck-pane-split", i));
            let width = ui.available_width() / (keys.len() - i) as f32;
            egui::SidePanel::left(split)
                .resizable(true)
                .default_width(width)
                .show_inside(ui, |ui| {
                    if pane(ui, app, key) {
                        to_close = Some(key.clone());
                    }
                });
        }
    }
    if close_button {
        to_close = app.focused_pane.clone();
    }
    if let Some(key) = to_close {
        embedding::close_pane(app, &key);
    }
}

/// Renders one terminal pane for session `key`, syncing focus to it.
///
/// The pane uses the session's unique id and per-key scrollback. When it holds
/// keyboard focus it becomes the focused pane, so the shared top bar follows it.
///
/// # Arguments
///
/// * `ui` - The egui ui for this column.
/// * `app` - The application state to read and mutate.
/// * `key` - The session key this pane shows.
///
/// # Returns
///
/// `true` when this pane asked to close (or its child exited).
fn pane(ui: &mut egui::Ui, app: &mut DeckApp, key: &str) -> bool {
    let id = terminal::pane_id(key);
    let focused = app.focused_pane.as_deref() == Some(key);
    if app.panes.len() > 1 {
        let title = pane_title(app, key);
        let running = app
            .sessions
            .get_mut(key)
            .map(|s| s.is_running())
            .unwrap_or(false);
        header(ui, &title, running, focused);
    }
    let scroll = app.term_scroll.entry(key.to_string()).or_insert(0);
    let close = match app.sessions.get_mut(key) {
        Some(session) => terminal::render(ui, id, session, scroll).0,
        None => false,
    };
    if ui.memory(|m| m.has_focus(id)) {
        app.focused_pane = Some(key.to_string());
    }
    close
}

/// Paints a pane's header: a 2px focus cap over a title + live/ended strip.
///
/// # Arguments
///
/// * `ui` - The egui ui for this column.
/// * `title` - The pane's session title.
/// * `running` - Whether the session's child is still alive.
/// * `focused` - Whether this pane holds keyboard focus.
fn header(ui: &mut egui::Ui, title: &str, running: bool, focused: bool) {
    let width = ui.available_width();
    let (cap, _) = ui.allocate_exact_size(Vec2::new(width, 2.0), Sense::hover());
    let cap_color = if focused {
        design::ACCENT
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(cap, 0.0, cap_color);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, design::TERM_HEADER);
    let mid = rect.center().y;
    painter.text(
        Pos2::new(rect.left() + 12.0, mid),
        Align2::LEFT_CENTER,
        title,
        FontId::monospace(design::SIZE_SECTION),
        design::TITLE_UNSEL,
    );
    let (marker, color) = if running {
        ("\u{25cf} live".to_string(), design::ACCENT)
    } else {
        ("ended \u{b7} \u{21b5} close".to_string(), design::CAPTION)
    };
    painter.text(
        Pos2::new(rect.right() - 12.0, mid),
        Align2::RIGHT_CENTER,
        marker,
        FontId::monospace(design::SIZE_CAPTION),
        color,
    );
}

/// Resolves a pane key to a short display title.
///
/// # Arguments
///
/// * `app` - The application state to read.
/// * `key` - The pane key (session id, or `new:<dir>`).
///
/// # Returns
///
/// The session's title, the new-session folder name, or "session".
fn pane_title(app: &DeckApp, key: &str) -> String {
    if let Some(dir) = key.strip_prefix("new:") {
        return dir.rsplit('/').next().unwrap_or(dir).to_string();
    }
    app.snapshot
        .sessions
        .iter()
        .find(|s| s.session_id == key)
        .map(|s| s.title.clone())
        .unwrap_or_else(|| "session".to_string())
}
