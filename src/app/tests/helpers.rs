use crate::data::jobs::JobState;
use crate::data::snapshot::{Session, Snapshot};

/// Builds a minimal done-state session with the given id.
///
/// # Arguments
///
/// * `id` - Session id, also used as the title.
///
/// # Returns
///
/// The session.
pub fn session(id: &str) -> Session {
    session_in_state(id, JobState::Done)
}

/// Builds a minimal session with the given id and state.
///
/// # Arguments
///
/// * `id` - Session id, also used as the title.
/// * `state` - Lifecycle state of the session.
///
/// # Returns
///
/// The session.
pub fn session_in_state(id: &str, state: JobState) -> Session {
    Session {
        session_id: id.to_string(),
        title: id.to_string(),
        state,
        detail: None,
        intent: None,
        cwd: None,
        branch: None,
        is_foreground: false,
        is_alive: false,
        updated_at_ms: None,
        result: None,
        job_short: None,
    }
}

/// Builds a snapshot holding done sessions with the given ids.
///
/// # Arguments
///
/// * `ids` - Session ids in snapshot order.
///
/// # Returns
///
/// The snapshot.
pub fn snapshot(ids: &[&str]) -> Snapshot {
    Snapshot {
        sessions: ids.iter().map(|id| session(id)).collect(),
    }
}
