use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

/// Width of the help overlay box, in columns.
const BOX_WIDTH: u16 = 50;
/// Height of the help overlay box, in rows.
const BOX_HEIGHT: u16 = 16;

/// The keybindings listed in the overlay, one per line.
const BINDINGS: &[&str] = &[
    "j/k        select",
    "J/K        move to section",
    "s          new section",
    "e          rename section",
    "d          delete section",
    "space      fold / unfold the section at the cursor",
    "r          rename session",
    "⏎          open conversation (embedded)",
    "Ctrl-]     exit conversation",
    "o          resume in new terminal",
    "y          copy session id",
    "tab        toggle pane",
    "?          help",
    "q          quit",
];

/// Renders the centered keybinding help overlay.
///
/// Clears the region under the box first, then draws a bordered paragraph
/// listing every binding with a dismiss footer. The box is centered within
/// `area` and clamped when the terminal is smaller than the box.
///
/// # Arguments
///
/// * `frame` - The ratatui frame to render into.
/// * `area` - The full screen area to center the overlay within.
pub fn render(frame: &mut Frame, area: Rect) {
    let popup = centered_rect(area, BOX_WIDTH, BOX_HEIGHT);
    frame.render_widget(Clear, popup);
    let block = Block::default().borders(Borders::ALL).title(" help ");
    let mut lines: Vec<Line<'static>> = BINDINGS
        .iter()
        .map(|b| Line::raw((*b).to_string()))
        .collect();
    lines.push(Line::default());
    lines.push(
        Line::styled(
            "press any key to close",
            Style::default().add_modifier(Modifier::DIM),
        )
        .centered(),
    );
    frame.render_widget(Paragraph::new(lines).block(block), popup);
}

/// Computes a centered `width`×`height` rect within `area`, clamped to fit.
///
/// # Arguments
///
/// * `area` - The bounding area.
/// * `width` - Desired box width.
/// * `height` - Desired box height.
///
/// # Returns
///
/// The centered rect, shrunk to `area` when the area is smaller.
fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    let x = area.x + (area.width - w) / 2;
    let y = area.y + (area.height - h) / 2;
    Rect::new(x, y, w, h)
}
