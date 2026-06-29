use crate::data::jobs::JobState;
use crate::data::snapshot::{Session, Snapshot};
use crate::listing::render;

/// Builds a display session with overridable title, state and liveness.
fn session(title: &str, state: JobState, is_alive: bool, is_foreground: bool) -> Session {
    Session {
        session_id: format!("id-{title}"),
        title: title.to_string(),
        state,
        detail: Some("waiting on permission".to_string()),
        intent: None,
        cwd: Some("/Users/dev/projects/web-app".to_string()),
        branch: None,
        is_foreground,
        is_alive,
        updated_at_ms: Some(880_000),
        result: None,
        job_short: None,
    }
}

/// The table has a header and one aligned row per session.
#[test]
fn renders_header_and_rows() {
    let snap = Snapshot {
        sessions: vec![session("web perf analysis", JobState::Blocked, true, false)],
    };
    let out = render(&snap, 1_000_000);
    assert!(out.contains("STATE"));
    assert!(out.contains("TITLE"));
    assert!(out.contains("blocked"));
    assert!(out.contains("web perf analysis"));
    assert!(out.contains("waiting on permission"));
    assert!(out.contains("projects/web-app"));
    assert!(out.contains("2m ago"));
}

/// Titles longer than their column truncate with an ellipsis.
#[test]
fn truncates_long_title() {
    let long = "t".repeat(80);
    let snap = Snapshot {
        sessions: vec![session(&long, JobState::Done, false, false)],
    };
    let out = render(&snap, 1_000_000);
    assert!(out.contains('…'));
    assert!(!out.contains(&long));
}

/// Foreground sessions and dead-but-active states carry markers.
#[test]
fn fg_and_stale_markers() {
    let snap = Snapshot {
        sessions: vec![
            session("fg one", JobState::Working, true, true),
            session("stale one", JobState::Blocked, false, false),
            session("done one", JobState::Done, false, false),
        ],
    };
    let out = render(&snap, 1_000_000);
    assert!(out.contains("working·fg"));
    assert!(out.contains("blocked·stale"));
    assert!(!out.contains("done·stale"));
}

/// An empty snapshot renders a friendly message instead of a bare header.
#[test]
fn empty_snapshot_message() {
    let out = render(&Snapshot::default(), 1_000_000);
    assert!(out.contains("no sessions found"));
}
