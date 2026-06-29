use std::path::Path;
use std::process::Command;

use crate::data::live::{Liveness, UnixLiveness, parse_live_session};

/// Parses the background-session fixture and pins its key fields.
#[test]
fn parses_bg_fixture() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/session_bg_busy.json"
    ));
    let session = parse_live_session(path).expect("fixture should parse");
    assert_eq!(session.pid, Some(2031));
    assert_eq!(session.kind.as_deref(), Some("bg"));
    assert!(!session.is_foreground());
    assert!(session.job_id.is_some());
    assert_eq!(session.status.as_deref(), Some("idle"));
}

/// Parses the foreground-session fixture and pins its key fields.
#[test]
fn parses_fg_fixture() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/session_fg.json"
    ));
    let session = parse_live_session(path).expect("fixture should parse");
    assert!(session.is_foreground());
    assert_eq!(session.status.as_deref(), Some("busy"));
}

/// A non-JSON registry file yields an Err instead of panicking.
#[test]
fn corrupt_file_errors_without_panic() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/tests/fixtures/session_corrupt.json"
    ));
    assert!(parse_live_session(path).is_err());
}

/// UnixLiveness reports false for the pid of a child that has been reaped.
///
/// Spawning and reaping a real child guarantees a just-freed pid without
/// assuming a platform pid ceiling: a hardcoded 999999 can be a valid pid on
/// Linux, where pid_max may reach 4194304. Pid allocation is sequential, so
/// the freed pid is not reused before the probe runs.
#[test]
fn unix_liveness_dead_pid_is_false() {
    let mut child = Command::new("/usr/bin/true")
        .spawn()
        .expect("spawning /usr/bin/true");
    let pid = child.id() as i32;
    child.wait().expect("waiting for /usr/bin/true");
    assert!(!UnixLiveness.is_alive(pid));
}

/// UnixLiveness reports true for the test process's own pid.
#[test]
fn unix_liveness_own_process_is_alive() {
    assert!(UnixLiveness.is_alive(std::process::id() as i32));
}
