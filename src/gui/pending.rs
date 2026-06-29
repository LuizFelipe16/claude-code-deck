use std::collections::BTreeSet;

use crate::gui::DeckApp;

/// A just-created session awaited until it first appears in a scan.
#[derive(Default)]
pub(super) struct Pending {
    /// Session ids that already existed when the new session was spawned.
    pub(super) seen: BTreeSet<String>,
    /// Working directory the new session was created in.
    pub(super) cwd: String,
}

/// Records the sessions present before a new one is spawned in `cwd`.
///
/// # Arguments
///
/// * `existing` - Ids of all sessions currently known.
/// * `cwd` - The working directory the new session is created in.
///
/// # Returns
///
/// The marker to store until the new session appears.
pub(super) fn awaiting(existing: impl Iterator<Item = String>, cwd: &str) -> Pending {
    Pending {
        seen: existing.collect(),
        cwd: cwd.to_string(),
    }
}

/// Picks the newly created session: matching cwd, previously unseen, newest.
///
/// `claude` writes the session after spawn, so it shows up as an id absent from
/// the pre-spawn set with the chosen working directory. The newest such session
/// (by update time) is taken to tolerate an unrelated session in the same cwd.
///
/// # Arguments
///
/// * `sessions` - `(id, cwd, updated_at_ms)` for every current session.
/// * `pending` - The marker recorded at creation time.
///
/// # Returns
///
/// The id of the new session, or `None` if it has not appeared yet.
pub(super) fn newly_created(
    sessions: &[(String, Option<String>, Option<u64>)],
    pending: &Pending,
) -> Option<String> {
    sessions
        .iter()
        .filter(|(id, cwd, _)| {
            cwd.as_deref() == Some(pending.cwd.as_str()) && !pending.seen.contains(id)
        })
        .max_by_key(|(_, _, updated)| updated.unwrap_or(0))
        .map(|(id, _, _)| id.clone())
}

/// Resolves a pending creation against the current snapshot.
///
/// When the awaited session has appeared it is selected (and scrolled into
/// view) and the marker cleared; otherwise the marker is kept for a later scan.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
pub(super) fn resolve(app: &mut DeckApp) {
    let found = match app.pending_new.as_ref() {
        Some(pending) => {
            let sessions: Vec<_> = app
                .snapshot
                .sessions
                .iter()
                .map(|s| (s.session_id.clone(), s.cwd.clone(), s.updated_at_ms))
                .collect();
            newly_created(&sessions, pending)
        }
        None => return,
    };
    if let Some(id) = found {
        app.select(&id);
        app.scroll_to_selected = true;
        app.pending_new = None;
    }
}
