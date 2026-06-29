use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::app::view::{self, Row};
use crate::app::{AppState, Focus};
use crate::data::jobs::JobState;

/// Renders the sessions sidebar grouped by user sections.
///
/// Sections appear in config order with a bold header row showing the fold
/// arrow, uppercased name and member count; collapsed sections show only
/// their header. The selected session row is highlighted and kept visible
/// by scrolling; the pane border reflects whether the sidebar has focus.
///
/// # Arguments
///
/// * `frame` - The ratatui frame to render into.
/// * `area` - Region allotted to the sidebar.
/// * `app` - Current application state.
pub fn render(frame: &mut Frame, area: Rect, app: &AppState) {
    let (lines, selected_row) = build_lines(app);
    let viewport = area.height.saturating_sub(2) as usize;
    let offset = scroll_offset(selected_row, viewport);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" sessions ")
        .border_style(border_style(app.focus == Focus::Sidebar));
    let paragraph = Paragraph::new(lines)
        .block(block)
        .scroll((offset as u16, 0));
    frame.render_widget(paragraph, area);
}

/// Builds the sidebar lines and locates the selected session's row.
///
/// Walks the view rows: one bold header per section, then one
/// glyph-prefixed row per visible session, with the selected row reversed.
///
/// # Arguments
///
/// * `app` - Current application state.
///
/// # Returns
///
/// The display lines and the index of the selected session's row within
/// them (0 when nothing is selected).
fn build_lines(app: &AppState) -> (Vec<Line<'static>>, usize) {
    let mut lines = Vec::new();
    let mut selected_row = 0;
    for (position, row) in view::rows(&app.snapshot, &app.config, &app.collapsed)
        .into_iter()
        .enumerate()
    {
        let selected = position == app.selected;
        if selected {
            selected_row = lines.len();
        }
        match row {
            Row::Header {
                name,
                count,
                collapsed,
                ..
            } => lines.push(header_line(name, count, collapsed, selected)),
            Row::Session { session, .. } => {
                lines.push(session_line(session.state, &session.title, selected));
            }
        }
    }
    (lines, selected_row)
}

/// Builds a bold section header line: fold arrow, name and count.
///
/// # Arguments
///
/// * `name` - Section display name, rendered uppercased.
/// * `count` - Number of sessions in the section.
/// * `collapsed` - Whether the section is folded.
/// * `selected` - Whether the cursor is on this header.
///
/// # Returns
///
/// The styled header line.
fn header_line(name: &str, count: usize, collapsed: bool, selected: bool) -> Line<'static> {
    let arrow = if collapsed { "▸" } else { "▾" };
    let mut style = Style::default().add_modifier(Modifier::BOLD);
    if selected {
        style = style.add_modifier(Modifier::REVERSED);
    }
    Line::styled(format!("{arrow} {} ({count})", name.to_uppercase()), style)
}

/// Builds one session row: state glyph plus title, highlighted if selected.
///
/// # Arguments
///
/// * `state` - The session's lifecycle state, picking the glyph.
/// * `title` - The session's display title.
/// * `selected` - Whether this row is the current selection.
///
/// # Returns
///
/// The styled line.
fn session_line(state: JobState, title: &str, selected: bool) -> Line<'static> {
    let style = if selected {
        Style::default().add_modifier(Modifier::REVERSED)
    } else {
        Style::default()
    };
    Line::styled(format!("{} {title}", state_glyph(state)), style)
}

/// Computes the vertical scroll offset keeping the selection visible.
///
/// # Arguments
///
/// * `selected_row` - Row index of the selection within the full list.
/// * `viewport` - Number of visible rows inside the borders.
///
/// # Returns
///
/// The number of leading rows to scroll past.
fn scroll_offset(selected_row: usize, viewport: usize) -> usize {
    if viewport == 0 || selected_row < viewport {
        0
    } else {
        selected_row + 1 - viewport
    }
}

/// Returns the one-character glyph for a state.
///
/// # Arguments
///
/// * `state` - Session lifecycle state.
///
/// # Returns
///
/// The glyph shown before the session title.
fn state_glyph(state: JobState) -> &'static str {
    match state {
        JobState::Blocked => "●",
        JobState::Working => "◐",
        JobState::Idle => "○",
        JobState::Done => "✓",
        JobState::Failed => "✗",
        JobState::Stopped | JobState::Other => "■",
    }
}

/// Returns the border style for a pane given its focus.
///
/// # Arguments
///
/// * `focused` - Whether the pane currently has focus.
///
/// # Returns
///
/// Bold white when focused, dim otherwise.
fn border_style(focused: bool) -> Style {
    if focused {
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::DIM)
    }
}
