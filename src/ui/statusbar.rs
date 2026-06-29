use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::AppState;
use crate::data::jobs::JobState;
use crate::data::snapshot::Snapshot;
use crate::ui::prompt;

/// Key hints shown on the right side of the status bar.
const HINTS: &str = "j/k select · ⏎ open · o resume · r rename · ? help · q quit";

/// Renders the bottom status bar: counts or notice, plus key hints.
///
/// An open prompt takes over the whole line. Otherwise the left side shows
/// a pending notice (dim yellow) or the aggregate state counts, and the
/// right side lists the key bindings; the bar renders dim, borderless.
///
/// # Arguments
///
/// * `frame` - The ratatui frame to render into.
/// * `area` - Region allotted to the status bar.
/// * `app` - Current application state.
pub fn render(frame: &mut Frame, area: Rect, app: &AppState) {
    if app.prompt.is_some() {
        prompt::render(frame, area, app);
        return;
    }
    let (left, left_style) = match &app.notice {
        Some(notice) => (
            notice.clone(),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::DIM),
        ),
        None => (
            counts_text(&app.snapshot),
            Style::default().add_modifier(Modifier::DIM),
        ),
    };
    let pad = (area.width as usize)
        .saturating_sub(left.chars().count() + HINTS.chars().count())
        .max(1);
    let line = Line::from(vec![
        Span::styled(left, left_style),
        Span::styled(
            format!("{}{HINTS}", " ".repeat(pad)),
            Style::default().add_modifier(Modifier::DIM),
        ),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}

/// Summarises the snapshot as ` · `-joined state counts.
///
/// Zero counts are omitted; an empty snapshot reads `no sessions`.
///
/// # Arguments
///
/// * `snapshot` - The current snapshot.
///
/// # Returns
///
/// The summary, e.g. `2 need input · 1 working · 3 done`.
fn counts_text(snapshot: &Snapshot) -> String {
    if snapshot.sessions.is_empty() {
        return "no sessions".to_string();
    }
    let parts: Vec<String> = [
        (JobState::Blocked, "need input"),
        (JobState::Working, "working"),
        (JobState::Done, "done"),
    ]
    .into_iter()
    .filter_map(|(state, label)| {
        let count = count_state(snapshot, state);
        (count > 0).then(|| format!("{count} {label}"))
    })
    .collect();
    parts.join(" · ")
}

/// Counts the sessions in a given state.
///
/// # Arguments
///
/// * `snapshot` - The current snapshot.
/// * `state` - The state to count.
///
/// # Returns
///
/// The number of sessions in `state`.
fn count_state(snapshot: &Snapshot, state: JobState) -> usize {
    snapshot
        .sessions
        .iter()
        .filter(|s| s.state == state)
        .count()
}
