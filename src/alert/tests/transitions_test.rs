use crate::alert::transitions::{TransitionKind, diff};
use crate::config::notify::NotifyPrefs;
use crate::data::jobs::JobState;
use crate::data::snapshot::{Session, Snapshot};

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
fn session(id: &str, state: JobState) -> Session {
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

/// Wraps sessions into a snapshot in the given order.
///
/// # Arguments
///
/// * `sessions` - Sessions in snapshot order.
///
/// # Returns
///
/// The snapshot.
fn snapshot(sessions: Vec<Session>) -> Snapshot {
    Snapshot { sessions }
}

/// Working → Blocked yields a Blocked transition carrying the detail.
#[test]
fn blocked_transition_detected() {
    let prev = snapshot(vec![session("s1", JobState::Working)]);
    let mut blocked = session("s1", JobState::Blocked);
    blocked.detail = Some("waiting for approval".to_string());
    let next = snapshot(vec![blocked]);
    let out = diff(&prev, &next, &NotifyPrefs::default());
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].session_id, "s1");
    assert_eq!(out[0].title, "s1");
    assert_eq!(out[0].kind, TransitionKind::Blocked);
    assert_eq!(out[0].body, "waiting for approval");
}

/// Working → Done yields a Done transition preferring the result text.
#[test]
fn done_transition_detected() {
    let prev = snapshot(vec![session("s1", JobState::Working)]);
    let mut done = session("s1", JobState::Done);
    done.result = Some("all tests pass".to_string());
    let next = snapshot(vec![done]);
    let out = diff(&prev, &next, &NotifyPrefs::default());
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].kind, TransitionKind::Done);
    assert_eq!(out[0].body, "all tests pass");
}

/// The very first scan (empty prev) never notifies.
#[test]
fn first_scan_silent() {
    let next = snapshot(vec![session("s1", JobState::Blocked)]);
    let out = diff(&snapshot(vec![]), &next, &NotifyPrefs::default());
    assert!(out.is_empty());
}

/// A session keeping its state produces no transition.
#[test]
fn unchanged_silent() {
    let prev = snapshot(vec![session("s1", JobState::Blocked)]);
    let next = snapshot(vec![session("s1", JobState::Blocked)]);
    let out = diff(&prev, &next, &NotifyPrefs::default());
    assert!(out.is_empty());
}

/// A session first seen already Done is silent: first sight never notifies.
#[test]
fn new_session_appearing_done_silent() {
    let prev = snapshot(vec![session("s1", JobState::Working)]);
    let next = snapshot(vec![
        session("s1", JobState::Working),
        session("s2", JobState::Done),
    ]);
    let out = diff(&prev, &next, &NotifyPrefs::default());
    assert!(out.is_empty());
}

/// Working → Failed is suppressed by the default prefs.
#[test]
fn failed_silent_by_default_pref() {
    let prev = snapshot(vec![session("s1", JobState::Working)]);
    let next = snapshot(vec![session("s1", JobState::Failed)]);
    let out = diff(&prev, &next, &NotifyPrefs::default());
    assert!(out.is_empty());
}

/// Working → Failed notifies once on_failed is enabled.
#[test]
fn failed_detected_when_enabled() {
    let prefs = NotifyPrefs {
        on_failed: true,
        ..NotifyPrefs::default()
    };
    let prev = snapshot(vec![session("s1", JobState::Working)]);
    let next = snapshot(vec![session("s1", JobState::Failed)]);
    let out = diff(&prev, &next, &prefs);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].kind, TransitionKind::Failed);
    assert_eq!(out[0].body, "failed");
}

/// Disabling on_blocked suppresses an otherwise reported transition.
#[test]
fn pref_off_suppresses_blocked() {
    let prefs = NotifyPrefs {
        on_blocked: false,
        ..NotifyPrefs::default()
    };
    let prev = snapshot(vec![session("s1", JobState::Working)]);
    let next = snapshot(vec![session("s1", JobState::Blocked)]);
    let out = diff(&prev, &next, &prefs);
    assert!(out.is_empty());
}
