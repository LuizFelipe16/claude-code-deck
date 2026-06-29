use crate::data::jobs::JobState;
use crate::data::snapshot::{Session, Snapshot};
use crate::data::time::relative_age;

#[cfg(test)]
mod tests;

const STATE_WIDTH: usize = 14;
const TITLE_WIDTH: usize = 34;
const DETAIL_WIDTH: usize = 44;
const DIR_WIDTH: usize = 28;

/// Renders a snapshot as an aligned plain-text table for `--list`.
///
/// Columns: STATE (with `·fg` for foreground sessions and `·stale` for
/// working/blocked sessions whose process is gone), TITLE, DETAIL, DIR
/// (last two path components of the cwd) and AGE. Long cells truncate with
/// an ellipsis. An empty snapshot renders a single friendly line instead.
///
/// # Arguments
///
/// * `snapshot` - Ordered sessions to render.
/// * `now_ms` - Current time in epoch milliseconds, for relative ages.
///
/// # Returns
///
/// The complete table as a string ending in a newline.
pub fn render(snapshot: &Snapshot, now_ms: u64) -> String {
    if snapshot.sessions.is_empty() {
        return "no sessions found under ~/.claude\n".to_string();
    }
    let mut out = format!(
        "{} {} {} {} AGE\n",
        cell("STATE", STATE_WIDTH),
        cell("TITLE", TITLE_WIDTH),
        cell("DETAIL", DETAIL_WIDTH),
        cell("DIR", DIR_WIDTH),
    );
    for session in &snapshot.sessions {
        out.push_str(&row(session, now_ms));
    }
    out
}

/// Renders one session as a table row ending in a newline.
///
/// # Arguments
///
/// * `session` - Session to render.
/// * `now_ms` - Current time in epoch milliseconds.
///
/// # Returns
///
/// The formatted row.
fn row(session: &Session, now_ms: u64) -> String {
    let age = session
        .updated_at_ms
        .map(|t| relative_age(now_ms, t))
        .unwrap_or_else(|| "-".to_string());
    let dir = session
        .cwd
        .as_deref()
        .map(dir_tail)
        .unwrap_or_else(|| "-".to_string());
    format!(
        "{} {} {} {} {}\n",
        cell(&state_label(session), STATE_WIDTH),
        cell(&session.title, TITLE_WIDTH),
        cell(session.detail.as_deref().unwrap_or("-"), DETAIL_WIDTH),
        cell(&dir, DIR_WIDTH),
        age,
    )
}

/// Builds the STATE cell text with foreground and staleness markers.
///
/// # Arguments
///
/// * `session` - Session whose state is rendered.
///
/// # Returns
///
/// The state name, suffixed with `·fg` for foreground sessions and `·stale`
/// for working/blocked sessions with no live process behind them.
fn state_label(session: &Session) -> String {
    let base = match session.state {
        JobState::Working => "working",
        JobState::Blocked => "blocked",
        JobState::Done => "done",
        JobState::Failed => "failed",
        JobState::Stopped => "stopped",
        JobState::Idle => "idle",
        JobState::Other => "other",
    };
    let mut label = base.to_string();
    if session.is_foreground {
        label.push_str("·fg");
    }
    let active = matches!(session.state, JobState::Working | JobState::Blocked);
    if active && !session.is_alive {
        label.push_str("·stale");
    }
    label
}

/// Extracts the last two components of a path for compact display.
///
/// # Arguments
///
/// * `cwd` - Absolute or relative path.
///
/// # Returns
///
/// The final two `/`-separated components joined by `/`, or the input when
/// it has fewer.
fn dir_tail(cwd: &str) -> String {
    let parts: Vec<&str> = cwd.split('/').filter(|p| !p.is_empty()).collect();
    match parts.as_slice() {
        [] => cwd.to_string(),
        [only] => (*only).to_string(),
        [.., a, b] => format!("{a}/{b}"),
    }
}

/// Fits text into a fixed-width column, truncating or padding as needed.
///
/// # Arguments
///
/// * `text` - Cell contents.
/// * `width` - Column width in characters.
///
/// # Returns
///
/// Exactly `width` characters: truncated with `…` when too long, padded
/// with spaces when too short.
fn cell(text: &str, width: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let shown: String = if chars.len() > width {
        let kept: String = chars[..width.saturating_sub(1)].iter().collect();
        format!("{kept}…")
    } else {
        text.to_string()
    };
    let pad = width.saturating_sub(shown.chars().count());
    format!("{shown}{}", " ".repeat(pad))
}
