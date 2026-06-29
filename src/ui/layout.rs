use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// The three regions of the claude-deck screen.
#[derive(Debug, Clone, Copy)]
pub struct Areas {
    /// Left pane listing sessions grouped by state.
    pub sidebar: Rect,
    /// Right pane showing the selected session's content.
    pub content: Rect,
    /// Single-line bar at the bottom with counts and key hints.
    pub statusbar: Rect,
}

/// Splits the terminal area into sidebar, content and status bar.
///
/// The sidebar takes 35% of the width (at least 30 columns) and the
/// content pane the rest; the status bar is one line tall across the full
/// width at the bottom.
///
/// # Arguments
///
/// * `area` - The full terminal area.
///
/// # Returns
///
/// The computed [`Areas`].
pub fn split(area: Rect) -> Areas {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);
    let sidebar_width = sidebar_width(area.width);
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(sidebar_width), Constraint::Min(0)])
        .split(rows[0]);
    Areas {
        sidebar: columns[0],
        content: columns[1],
        statusbar: rows[1],
    }
}

/// Computes the sidebar width: 35% of the terminal, at least 30 columns.
///
/// The result is clamped to the terminal width so narrow terminals never
/// overflow.
///
/// # Arguments
///
/// * `total` - Full terminal width in columns.
///
/// # Returns
///
/// The sidebar width in columns.
fn sidebar_width(total: u16) -> u16 {
    let percent = (u32::from(total) * 35 / 100) as u16;
    percent.max(30).min(total)
}
