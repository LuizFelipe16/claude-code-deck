use crate::embed::launch::{agent_view_args, embed_args, shell_wrap};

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

#[test]
fn shell_wrap_runs_claude_through_an_interactive_login_shell() {
    let (program, shell_args) =
        shell_wrap("/bin/zsh", &["attach".to_string(), "c8244112".to_string()]);
    assert_eq!(program, "/bin/zsh");
    assert_eq!(
        shell_args,
        vec![
            "-i".to_string(),
            "-l".to_string(),
            "-c".to_string(),
            "'claude' 'attach' 'c8244112'".to_string(),
        ]
    );
}

#[test]
fn shell_wrap_quotes_args_containing_spaces_or_quotes_safely() {
    let (_, shell_args) = shell_wrap(
        "/bin/zsh",
        &["--resume".to_string(), "it's a test".to_string()],
    );
    assert_eq!(
        shell_args[3],
        "'claude' '--resume' 'it'\\''s a test'".to_string()
    );
}
