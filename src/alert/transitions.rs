use std::collections::HashMap;

use crate::config::notify::NotifyPrefs;
use crate::data::jobs::JobState;
use crate::data::snapshot::{Session, Snapshot};

/// The kind of state change worth notifying about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionKind {
    /// The session now waits for user input.
    Blocked,
    /// The session finished successfully.
    Done,
    /// The session terminated with an error.
    Failed,
}

/// One notifiable state change of a session between two snapshots.
#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    /// Id of the session that changed state.
    pub session_id: String,
    /// Display title of the session, used as the notification title.
    pub title: String,
    /// Which kind of change happened.
    pub kind: TransitionKind,
    /// Notification body derived from the session's detail or result.
    pub body: String,
}

/// Diffs two snapshots into the transitions the prefs ask to be told about.
///
/// Only sessions present in both snapshots whose state changed can produce
/// a transition: sessions first seen in `next` (or gone from `prev`) stay
/// silent, so the first scan after startup never notifies. Output follows
/// the order of `next`.
///
/// # Arguments
///
/// * `prev` - The previously observed snapshot.
/// * `next` - The freshly scanned snapshot.
/// * `prefs` - Per-kind notification toggles.
///
/// # Returns
///
/// The transitions to notify, possibly empty.
pub fn diff(prev: &Snapshot, next: &Snapshot, prefs: &NotifyPrefs) -> Vec<Transition> {
    let prev_states: HashMap<&str, JobState> = prev
        .sessions
        .iter()
        .map(|s| (s.session_id.as_str(), s.state))
        .collect();
    next.sessions
        .iter()
        .filter(|session| {
            prev_states
                .get(session.session_id.as_str())
                .is_some_and(|old| *old != session.state)
        })
        .filter_map(|session| transition_for(session, prefs))
        .collect()
}

/// Maps a session's new state onto a transition, when prefs allow it.
///
/// # Arguments
///
/// * `session` - The session in its new state.
/// * `prefs` - Per-kind notification toggles.
///
/// # Returns
///
/// The transition, or `None` for unnotified states and disabled prefs.
fn transition_for(session: &Session, prefs: &NotifyPrefs) -> Option<Transition> {
    let (kind, body) = match session.state {
        JobState::Blocked if prefs.on_blocked => (
            TransitionKind::Blocked,
            session
                .detail
                .clone()
                .unwrap_or_else(|| "needs your input".to_string()),
        ),
        JobState::Done if prefs.on_done => (
            TransitionKind::Done,
            session
                .result
                .clone()
                .or_else(|| session.detail.clone())
                .unwrap_or_else(|| "finished".to_string()),
        ),
        JobState::Failed if prefs.on_failed => (
            TransitionKind::Failed,
            session
                .detail
                .clone()
                .unwrap_or_else(|| "failed".to_string()),
        ),
        _ => return None,
    };
    Some(Transition {
        session_id: session.session_id.clone(),
        title: session.title.clone(),
        kind,
        body,
    })
}
