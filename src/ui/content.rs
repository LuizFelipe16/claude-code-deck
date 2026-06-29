use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use crate::app::{AppState, Focus};
use crate::data::jobs::JobState;
use crate::data::snapshot::Session;

/// Renders the content pane for the selected session.
///
/// Shows title and state badge, the live `detail` line, intent, cwd,
/// branch, final result when present, and the cached timeline tail —
/// scrolled by `app.content_scroll`. With no selection it renders a
/// friendly empty-state hint. The pane border reflects focus.
///
/// # Arguments
///
/// * `frame` - The ratatui frame to render into.
/// * `area` - Region allotted to the content pane.
/// * `app` - Current application state.
pub fn render(frame: &mut Frame, area: Rect, app: &AppState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style(app.focus == Focus::Content));
    let paragraph = match app.selected_session() {
        Some(session) => Paragraph::new(body_lines(session, &app.timeline))
            .block(block.title(format!(" {} ", session.title)))
            .wrap(Wrap { trim: false })
            .scroll((app.content_scroll as u16, 0)),
        None if app.on_header() => Paragraph::new(section_hint(area))
            .block(block.title(" section "))
            .wrap(Wrap { trim: false }),
        None => Paragraph::new(empty_hint(area))
            .block(block.title(" claude-deck "))
            .wrap(Wrap { trim: false }),
    };
    frame.render_widget(paragraph, area);
}

/// Builds the hint shown when the cursor rests on a section header.
///
/// # Arguments
///
/// * `area` - The pane area, used to vertically centre the hint.
///
/// # Returns
///
/// Blank padding lines followed by the centred hint.
fn section_hint(area: Rect) -> Vec<Line<'static>> {
    let padding = (area.height.saturating_sub(3) / 2) as usize;
    let mut lines = vec![Line::default(); padding];
    lines.push(
        Line::styled(
            "section header — Space to fold or unfold · j/k to move",
            Style::default().add_modifier(Modifier::DIM),
        )
        .centered(),
    );
    lines
}

/// Builds the hint lines shown when no sessions exist.
///
/// # Arguments
///
/// * `area` - The pane area, used to vertically centre the hint.
///
/// # Returns
///
/// Blank padding lines followed by the centred hint.
fn empty_hint(area: Rect) -> Vec<Line<'static>> {
    let padding = (area.height.saturating_sub(3) / 2) as usize;
    let mut lines = vec![Line::default(); padding];
    lines.push(
        Line::styled(
            "no sessions found — launch a claude session to see it here",
            Style::default().add_modifier(Modifier::DIM),
        )
        .centered(),
    );
    lines
}

/// Builds the body lines for a selected session.
///
/// # Arguments
///
/// * `session` - The selected session.
/// * `timeline` - Cached timeline tail for the session, oldest first.
///
/// # Returns
///
/// The lines: badge, detail, intent/cwd/branch fields, optional result
/// section and the timeline.
fn body_lines(session: &Session, timeline: &[String]) -> Vec<Line<'static>> {
    let mut lines = vec![badge_line(session), Line::default()];
    if let Some(detail) = &session.detail {
        lines.push(Line::raw(detail.clone()));
        lines.push(Line::default());
    }
    if let Some(intent) = &session.intent {
        push_field(&mut lines, "intent", intent, 2);
    }
    if let Some(cwd) = &session.cwd {
        push_field(&mut lines, "cwd", cwd, 1);
    }
    if let Some(branch) = &session.branch {
        push_field(&mut lines, "branch", branch, 1);
    }
    if let Some(result) = &session.result {
        lines.push(Line::default());
        lines.push(section_header("result"));
        for line in result.lines().take(6) {
            lines.push(Line::raw(line.to_string()));
        }
    }
    lines.push(Line::default());
    lines.push(section_header("timeline"));
    for entry in timeline {
        lines.push(Line::raw(entry.clone()));
    }
    lines
}

/// Builds the state badge line: state name plus fg/stale markers.
///
/// A session is stale when it claims to be blocked or working but no live
/// process backs it.
///
/// # Arguments
///
/// * `session` - The selected session.
///
/// # Returns
///
/// The styled badge line.
fn badge_line(session: &Session) -> Line<'static> {
    let mut badge = state_name(session.state).to_string();
    if session.is_foreground {
        badge.push_str(" · fg");
    }
    let stale = matches!(session.state, JobState::Blocked | JobState::Working) && !session.is_alive;
    if stale {
        badge.push_str(" · stale");
    }
    Line::styled(badge, Style::default().add_modifier(Modifier::BOLD))
}

/// Appends a labelled field, value indented under a 10-column label.
///
/// # Arguments
///
/// * `lines` - The line buffer to append to.
/// * `label` - Field label rendered in the left column.
/// * `value` - Field value; only its first `max_lines` lines render.
/// * `max_lines` - Maximum number of value lines to keep.
fn push_field(lines: &mut Vec<Line<'static>>, label: &str, value: &str, max_lines: usize) {
    for (index, line) in value.lines().take(max_lines).enumerate() {
        let prefix = if index == 0 {
            format!("{label:<10}")
        } else {
            " ".repeat(10)
        };
        lines.push(Line::raw(format!("{prefix}{line}")));
    }
}

/// Builds a dim section header line.
///
/// # Arguments
///
/// * `title` - The section title.
///
/// # Returns
///
/// The styled header line.
fn section_header(title: &str) -> Line<'static> {
    Line::styled(
        title.to_string(),
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
}

/// Returns the lowercase display name of a state.
///
/// # Arguments
///
/// * `state` - Session lifecycle state.
///
/// # Returns
///
/// The state name as shown in the badge.
fn state_name(state: JobState) -> &'static str {
    match state {
        JobState::Blocked => "blocked",
        JobState::Working => "working",
        JobState::Idle => "idle",
        JobState::Done => "done",
        JobState::Failed => "failed",
        JobState::Stopped => "stopped",
        JobState::Other => "other",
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
