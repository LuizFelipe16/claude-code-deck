use std::path::Path;

use crate::data::jobs::{Job, JobState, parse_job};

/// Parses the blocked-job fixture and pins its key fields.
#[test]
fn parses_full_fixture() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/job_blocked_needs.json"
    ));
    let job = parse_job(path).expect("fixture should parse");
    assert_eq!(job.state, Some(JobState::Blocked));
    assert_eq!(job.name.as_deref(), Some("web performance analysis"));
    assert!(job.needs.is_some());
    assert!(job.suggested_reply.is_some());
    assert_eq!(
        job.session_id.as_deref(),
        Some("d5577671-a1b1-407e-ad1d-1f92d3c465f9")
    );
}

/// Parses the done-job fixture and pins its worktree fields.
#[test]
fn parses_worktree_fields() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/job_done_worktree.json"
    ));
    let job = parse_job(path).expect("fixture should parse");
    assert_eq!(
        job.worktree_path.as_deref(),
        Some("/Users/dev/projects/web-app/.claude/worktrees/fix-login-redirect")
    );
    assert_eq!(
        job.worktree_branch.as_deref(),
        Some("worktree-fix-login-redirect")
    );
    assert_eq!(job.state, Some(JobState::Done));
    let output = job.output.expect("output object should parse");
    assert!(output.result.is_some());
}

/// Parses the failed-job fixture into the Failed state.
#[test]
fn parses_failed_state() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/job_failed.json"
    ));
    let job = parse_job(path).expect("fixture should parse");
    assert_eq!(job.state, Some(JobState::Failed));
}

/// A job file with only state and sessionId parses with every other field None.
#[test]
fn tolerates_missing_optional_fields() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/job_minimal.json"
    ));
    let job = parse_job(path).expect("fixture should parse");
    assert_eq!(job.state, Some(JobState::Working));
    assert_eq!(job.session_id.as_deref(), Some("min-1"));
    assert!(job.detail.is_none());
    assert!(job.tempo.is_none());
    assert!(job.intent.is_none());
    assert!(job.name.is_none());
    assert!(job.name_source.is_none());
    assert!(job.resume_session_id.is_none());
    assert!(job.daemon_short.is_none());
    assert!(job.cli_version.is_none());
    assert!(job.cwd.is_none());
    assert!(job.origin_cwd.is_none());
    assert!(job.created_at.is_none());
    assert!(job.updated_at.is_none());
    assert!(job.first_terminal_at.is_none());
    assert!(job.backend.is_none());
    assert!(job.template.is_none());
    assert!(job.link_scan_path.is_none());
    assert!(job.needs.is_none());
    assert!(job.suggested_reply.is_none());
    assert!(job.worktree_path.is_none());
    assert!(job.worktree_branch.is_none());
    assert!(job.output.is_none());
}

/// A truncated state.json yields an Err instead of panicking.
#[test]
fn corrupt_file_errors_without_panic() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/job_corrupt.json"
    ));
    assert!(parse_job(path).is_err());
}

/// An unrecognised state value deserializes to JobState::Other.
#[test]
fn state_enum_unknown_value_maps_to_other() {
    let job: Job = serde_json::from_str(r#"{"state":"banana"}"#).expect("should parse");
    assert_eq!(job.state, Some(JobState::Other));
}

/// Keys absent from the Job struct are silently ignored.
#[test]
fn ignores_unknown_fields() {
    let job: Job = serde_json::from_str(r#"{"state":"working","flibbertigibbet":{"x":1}}"#)
        .expect("should parse");
    assert_eq!(job.state, Some(JobState::Working));
}
