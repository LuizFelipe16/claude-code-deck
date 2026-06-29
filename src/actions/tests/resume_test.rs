use std::cell::RefCell;

use crate::actions::resume::{
    Launcher, Terminal, build_invocation, detect, launch_resume, resume_command,
};

/// Records the program and args of each launch for assertions.
#[derive(Default)]
struct FakeLauncher {
    /// The last `(program, args)` pair passed to `launch`.
    calls: RefCell<Vec<(String, Vec<String>)>>,
}

impl Launcher for FakeLauncher {
    /// Stores the call instead of spawning a process.
    fn launch(&self, program: &str, args: &[String]) -> anyhow::Result<()> {
        self.calls
            .borrow_mut()
            .push((program.to_string(), args.to_vec()));
        Ok(())
    }
}

/// Inside tmux always wins over `$TERM_PROGRAM`.
#[test]
fn detect_prefers_tmux() {
    assert!(matches!(detect(Some("iTerm.app"), true), Terminal::Tmux));
}

/// `iTerm.app` maps to the iTerm terminal.
#[test]
fn detect_iterm() {
    assert!(matches!(detect(Some("iTerm.app"), false), Terminal::ITerm));
}

/// `ghostty` maps to the Ghostty terminal.
#[test]
fn detect_ghostty() {
    assert!(matches!(detect(Some("ghostty"), false), Terminal::Ghostty));
}

/// An unknown or missing terminal falls back to Terminal.app.
#[test]
fn detect_defaults_apple_terminal() {
    assert!(matches!(detect(None, false), Terminal::AppleTerminal));
    assert!(matches!(
        detect(Some("WezTerm"), false),
        Terminal::AppleTerminal
    ));
}

/// The resume command single-quotes the session id.
#[test]
fn resume_command_is_escaped() {
    assert_eq!(resume_command("abc-123"), "claude --resume 'abc-123'");
}

/// tmux opens a new window in the cwd running the command.
#[test]
fn tmux_invocation_argv() {
    let (program, args) = build_invocation(Terminal::Tmux, "/work", "claude --resume 'x'");
    assert_eq!(program, "tmux");
    assert_eq!(
        args,
        vec!["new-window", "-c", "/work", "claude --resume 'x'"]
    );
}

/// Terminal.app runs an AppleScript that cds and runs the command.
#[test]
fn apple_terminal_invocation_contains_cd_and_command() {
    let (program, args) = build_invocation(Terminal::AppleTerminal, "/work", "claude --resume 'x'");
    assert_eq!(program, "osascript");
    assert_eq!(args[0], "-e");
    assert!(args[1].contains("cd /work"));
    assert!(args[1].contains("claude --resume 'x'"));
    assert_eq!(args[2], "-e");
    assert!(args[3].contains("activate"));
}

/// iTerm creates a window via AppleScript carrying cwd and command.
#[test]
fn iterm_invocation_argv() {
    let (program, args) = build_invocation(Terminal::ITerm, "/work", "claude --resume 'x'");
    assert_eq!(program, "osascript");
    assert_eq!(args[0], "-e");
    assert!(args[1].contains("iTerm2"));
    assert!(args[1].contains("cd /work"));
    assert!(args[1].contains("claude --resume 'x'"));
}

/// Ghostty opens via `open` with working-directory and the command.
#[test]
fn ghostty_invocation_argv() {
    let (program, args) = build_invocation(Terminal::Ghostty, "/work", "claude --resume 'x'");
    assert_eq!(program, "open");
    assert_eq!(
        args,
        vec![
            "-na",
            "Ghostty",
            "--args",
            "--working-directory",
            "/work",
            "-e",
            "claude --resume 'x'",
        ]
    );
}

/// End-to-end: launch_resume passes the built argv to the launcher.
#[test]
fn launch_resume_calls_launcher_with_built_argv() {
    let launcher = FakeLauncher::default();
    launch_resume(&launcher, Terminal::AppleTerminal, "/work", "abc-123").unwrap();
    let calls = launcher.calls.borrow();
    assert_eq!(calls.len(), 1);
    let (program, args) = &calls[0];
    assert_eq!(program, "osascript");
    assert_eq!(args[0], "-e");
    assert!(args[1].contains("/work"));
    assert!(args[1].contains("claude --resume"));
    assert!(args[1].contains("abc-123"));
}
