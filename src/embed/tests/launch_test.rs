use crate::embed::launch::{agent_view_args, embed_args};

/// A live background agent is attached by its short id, not resumed.
#[test]
fn live_bg_attaches() {
    assert_eq!(
        embed_args(
            true,
            Some("c8244112"),
            "c8244112-aa5c-4033-8e6a-1b8e1d1982f4"
        ),
        vec!["attach".to_string(), "c8244112".to_string()]
    );
}

/// An ended session is reopened with --resume by its full id.
#[test]
fn ended_session_resumes() {
    assert_eq!(
        embed_args(
            false,
            Some("c8244112"),
            "c8244112-aa5c-4033-8e6a-1b8e1d1982f4"
        ),
        vec![
            "--resume".to_string(),
            "c8244112-aa5c-4033-8e6a-1b8e1d1982f4".to_string()
        ]
    );
}

/// A live session with no short id falls back to resume.
#[test]
fn live_without_short_resumes() {
    assert_eq!(
        embed_args(true, None, "abc-123"),
        vec!["--resume".to_string(), "abc-123".to_string()]
    );
}

/// A blank short id is treated as missing and falls back to resume.
#[test]
fn blank_short_resumes() {
    assert_eq!(
        embed_args(true, Some(""), "abc-123"),
        vec!["--resume".to_string(), "abc-123".to_string()]
    );
}

/// Creating a session opens the background-agent view.
#[test]
fn new_opens_agent_view() {
    assert_eq!(agent_view_args(), vec!["agents".to_string()]);
}
