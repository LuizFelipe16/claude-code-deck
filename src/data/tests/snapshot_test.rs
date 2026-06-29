use std::path::Path;

use crate::data::jobs::{Job, JobState};
use crate::data::live::{LiveSession, Liveness};
use crate::data::snapshot::{merge, scan};

/// Test double reporting only an allow-listed set of pids as alive.
struct FakeLiveness(Vec<i32>);

impl Liveness for FakeLiveness {
    /// Reports liveness from the allow-list given at construction.
    fn is_alive(&self, pid: i32) -> bool {
        self.0.contains(&pid)
    }
}

/// Builds a job fixture with the fields the merge logic consumes.
fn job(state: JobState, sid: &str, updated_at: &str) -> Job {
    Job {
        state: Some(state),
        session_id: Some(sid.to_string()),
        updated_at: Some(updated_at.to_string()),
        name: Some(format!("job {sid}")),
        ..Default::default()
    }
}

/// Builds a live registry fixture with the fields the merge logic consumes.
fn live(sid: &str, pid: i32, kind: &str, status: &str) -> LiveSession {
    LiveSession {
        pid: Some(pid),
        session_id: Some(sid.to_string()),
        kind: Some(kind.to_string()),
        status: Some(status.to_string()),
        name: Some(format!("live {sid}")),
        updated_at: Some(1_000_000),
        ..Default::default()
    }
}

/// A job and a registry entry with the same id collapse into one session.
#[test]
fn merges_and_dedupes() {
    let snap = merge(
        vec![job(JobState::Working, "a", "2026-06-09T10:00:00Z")],
        vec![live("a", 10, "bg", "busy")],
        &FakeLiveness(vec![10]),
    );
    assert_eq!(snap.sessions.len(), 1);
    let s = &snap.sessions[0];
    assert!(s.is_alive);
    assert!(!s.is_foreground);
    assert_eq!(s.state, JobState::Working);
}

/// A busy foreground-only registry entry becomes a working fg session.
#[test]
fn fg_only_session_included() {
    let snap = merge(
        vec![],
        vec![live("f", 42, "fg", "busy")],
        &FakeLiveness(vec![42]),
    );
    assert_eq!(snap.sessions.len(), 1);
    let s = &snap.sessions[0];
    assert!(s.is_foreground);
    assert_eq!(s.state, JobState::Working);
    assert!(s.detail.as_deref().unwrap_or_default().contains("42"));
}

/// An idle foreground session maps to the Idle state.
#[test]
fn idle_fg_maps_to_idle() {
    let snap = merge(
        vec![],
        vec![live("f", 42, "fg", "idle")],
        &FakeLiveness(vec![42]),
    );
    assert_eq!(snap.sessions[0].state, JobState::Idle);
}

/// A registry entry whose pid is dead is a stale file and is omitted.
#[test]
fn dead_live_only_entry_omitted() {
    let snap = merge(
        vec![],
        vec![live("f", 42, "fg", "busy")],
        &FakeLiveness(vec![]),
    );
    assert!(snap.sessions.is_empty());
}

/// A live, busy process reads as working even over a stale job state.
#[test]
fn live_busy_overrides_job_state() {
    let snap = merge(
        vec![job(JobState::Done, "a", "2026-06-09T10:00:00Z")],
        vec![live("a", 10, "bg", "busy")],
        &FakeLiveness(vec![10]),
    );
    assert_eq!(snap.sessions[0].state, JobState::Working);
    assert!(snap.sessions[0].is_alive);
}

/// A waiting live process reads as blocked (needs input).
#[test]
fn live_waiting_is_blocked() {
    let snap = merge(
        vec![job(JobState::Working, "a", "2026-06-09T10:00:00Z")],
        vec![live("a", 10, "bg", "waiting")],
        &FakeLiveness(vec![10]),
    );
    assert_eq!(snap.sessions[0].state, JobState::Blocked);
}

/// A waiting registry-only session reads as blocked.
#[test]
fn live_only_waiting_is_blocked() {
    let snap = merge(
        vec![],
        vec![live("f", 42, "fg", "waiting")],
        &FakeLiveness(vec![42]),
    );
    assert_eq!(snap.sessions[0].state, JobState::Blocked);
}

/// An idle live process keeps the job's recorded state (e.g. blocked).
#[test]
fn live_idle_keeps_job_state() {
    let snap = merge(
        vec![job(JobState::Blocked, "a", "2026-06-09T10:00:00Z")],
        vec![live("a", 10, "bg", "idle")],
        &FakeLiveness(vec![10]),
    );
    assert_eq!(snap.sessions[0].state, JobState::Blocked);
}

/// A job with no registry entry is shown but not alive.
#[test]
fn job_without_live_is_not_alive() {
    let snap = merge(
        vec![job(JobState::Done, "a", "2026-06-09T10:00:00Z")],
        vec![],
        &FakeLiveness(vec![]),
    );
    assert_eq!(snap.sessions.len(), 1);
    assert!(!snap.sessions[0].is_alive);
}

/// States order blocked → working → done regardless of recency.
#[test]
fn ordering_blocked_first() {
    let snap = merge(
        vec![
            job(JobState::Done, "d", "2026-06-09T12:00:00Z"),
            job(JobState::Blocked, "b", "2026-06-09T08:00:00Z"),
            job(JobState::Working, "w", "2026-06-09T10:00:00Z"),
        ],
        vec![],
        &FakeLiveness(vec![]),
    );
    let ids: Vec<&str> = snap
        .sessions
        .iter()
        .map(|s| s.session_id.as_str())
        .collect();
    assert_eq!(ids, vec!["b", "w", "d"]);
}

/// Within one state the most recently updated session comes first.
#[test]
fn newest_first_within_state() {
    let snap = merge(
        vec![
            job(JobState::Done, "old", "2026-06-09T08:00:00Z"),
            job(JobState::Done, "new", "2026-06-09T12:00:00Z"),
        ],
        vec![],
        &FakeLiveness(vec![]),
    );
    let ids: Vec<&str> = snap
        .sessions
        .iter()
        .map(|s| s.session_id.as_str())
        .collect();
    assert_eq!(ids, vec!["new", "old"]);
}

/// Nonexistent data directories produce an empty snapshot, not an error.
#[test]
fn unreadable_dirs_yield_empty() {
    let snap = scan(
        Path::new("/nonexistent/jobs"),
        Path::new("/nonexistent/sessions"),
        &FakeLiveness(vec![]),
    );
    assert!(snap.sessions.is_empty());
}
