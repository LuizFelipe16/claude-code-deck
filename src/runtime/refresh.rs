use crate::alert::channel::ChannelKind;
use crate::alert::transitions;
use crate::app::AppState;
use crate::data::live::UnixLiveness;
use crate::runtime::{TIMELINE_LINES, notify};
use crate::{data, home_dir};

/// Rescans `~/.claude`, notifies on transitions and refreshes caches.
///
/// The diff runs over post-overlay snapshots, so notifications carry the
/// user's renamed titles. The first scan diffs against the empty snapshot
/// and is therefore silent.
///
/// # Arguments
///
/// * `app` - Application state to refresh.
/// * `channel` - Notification channel for transition alerts.
pub(super) fn refresh_and_notify(app: &mut AppState, channel: ChannelKind) {
    let home = home_dir();
    let next = data::snapshot::scan(
        &home.join(".claude/jobs"),
        &home.join(".claude/sessions"),
        &UnixLiveness,
    );
    let prev = std::mem::take(&mut app.snapshot);
    app.set_snapshot(next);
    let transitions = transitions::diff(&prev, &app.snapshot, &app.config.notify);
    notify::announce(app, channel, transitions);
    refresh_timeline(app);
}

/// Reloads the cached timeline tail for the selected session.
///
/// # Arguments
///
/// * `app` - Application state whose timeline cache is rebuilt.
pub(super) fn refresh_timeline(app: &mut AppState) {
    app.timeline = app
        .selected_session()
        .and_then(|s| s.job_short.clone())
        .map(|short| {
            let path = home_dir()
                .join(".claude/jobs")
                .join(short)
                .join("timeline.jsonl");
            data::timeline::tail(&path, TIMELINE_LINES)
        })
        .unwrap_or_default();
}
