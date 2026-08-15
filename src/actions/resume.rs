use std::process::{Command, Stdio};

use anyhow::Context;

/// Spawns a terminal command; mocked in tests.
pub trait Launcher {
    /// Spawns `program` with `args`, returning before it exits.
    ///
    /// # Arguments
    ///
    /// * `program` - Program to execute.
    /// * `args` - Arguments to pass.
    ///
    /// # Errors
    ///
    /// When the process cannot be spawned.
    fn launch(&self, program: &str, args: &[String]) -> anyhow::Result<()>;
}

/// [`Launcher`] that really spawns a detached, long-lived terminal process.
pub struct RealLauncher;

impl Launcher for RealLauncher {
    /// Spawns the program with nulled stdio and does not wait for it.
    ///
    /// The launched terminal outlives claude-deck, so the child is never
    /// reaped here.
    ///
    /// # Arguments
    ///
    /// * `program` - Program to execute.
    /// * `args` - Arguments to pass.
    ///
    /// # Errors
    ///
    /// When spawning the process fails.
    fn launch(&self, program: &str, args: &[String]) -> anyhow::Result<()> {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("failed to spawn {program}"))?;
        Ok(())
    }
}

/// The terminal emulator a resume opens a new window or pane in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum Terminal {
    /// Inside a tmux server: open a new window.
    Tmux,
    /// iTerm2: create a window via AppleScript.
    ITerm,
    /// macOS Terminal.app: run a `do script` via AppleScript.
    AppleTerminal,
    /// Ghostty: launch via `open -na Ghostty`.
    Ghostty,
}

/// Picks the terminal to resume in from the environment.
///
/// # Arguments
///
/// * `term_program` - Value of `$TERM_PROGRAM`, when set.
/// * `inside_tmux` - Whether `$TMUX` is non-empty.
///
/// # Returns
///
/// Tmux when inside tmux; otherwise the terminal matching `$TERM_PROGRAM`,
/// defaulting to Terminal.app.
pub fn detect(term_program: Option<&str>, inside_tmux: bool) -> Terminal {
    if inside_tmux {
        return Terminal::Tmux;
    }
    match term_program {
        Some("iTerm.app") => Terminal::ITerm,
        Some("ghostty") => Terminal::Ghostty,
        _ => Terminal::AppleTerminal,
    }
}

/// Builds the shell command that resumes a session.
///
/// # Arguments
///
/// * `session_id` - The session to resume.
///
/// # Returns
///
/// `claude --resume '<id>'`, with the id single-quote-escaped.
pub fn resume_command(session_id: &str) -> String {
    format!("claude --resume {}", shell_quote(session_id))
}

/// Single-quotes a value for safe interpolation into `/bin/sh`.
///
/// # Arguments
///
/// * `value` - The raw value to quote.
///
/// # Returns
///
/// The value wrapped in single quotes with embedded quotes escaped.
pub(crate) fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Builds the `(program, args)` invocation for a terminal, without running it.
///
/// # Arguments
///
/// * `term` - The terminal to open the command in.
/// * `cwd` - Working directory the command should start in.
/// * `command` - The shell command to run (e.g. from [`resume_command`]).
///
/// # Returns
///
/// The program to spawn and its argument vector.
pub fn build_invocation(term: Terminal, cwd: &str, command: &str) -> (String, Vec<String>) {
    match term {
        Terminal::Tmux => (
            "tmux".to_string(),
            vec![
                "new-window".to_string(),
                "-c".to_string(),
                cwd.to_string(),
                command.to_string(),
            ],
        ),
        Terminal::AppleTerminal => apple_terminal_invocation(cwd, command),
        Terminal::ITerm => iterm_invocation(cwd, command),
        Terminal::Ghostty => (
            "open".to_string(),
            vec![
                "-na".to_string(),
                "Ghostty".to_string(),
                "--args".to_string(),
                "--working-directory".to_string(),
                cwd.to_string(),
                "-e".to_string(),
                command.to_string(),
            ],
        ),
    }
}

/// Builds the osascript invocation that drives Terminal.app.
///
/// # Arguments
///
/// * `cwd` - Working directory to cd into.
/// * `command` - The shell command to run.
///
/// # Returns
///
/// `osascript` with a `do script` `-e` and a focusing `activate` `-e`.
fn apple_terminal_invocation(cwd: &str, command: &str) -> (String, Vec<String>) {
    let inner = applescript_quote(&format!("cd {cwd} && {command}"));
    let do_script = format!("tell application \"Terminal\" to do script {inner}");
    let activate = "tell application \"Terminal\" to activate".to_string();
    (
        "osascript".to_string(),
        vec!["-e".to_string(), do_script, "-e".to_string(), activate],
    )
}

/// Builds the osascript invocation that drives iTerm2.
///
/// # Arguments
///
/// * `cwd` - Working directory to cd into.
/// * `command` - The shell command to run.
///
/// # Returns
///
/// `osascript` with one `-e` creating a window running the command.
fn iterm_invocation(cwd: &str, command: &str) -> (String, Vec<String>) {
    let inner = applescript_quote(&format!("cd {cwd} && {command}"));
    let script = format!(
        "tell application \"iTerm2\" to create window with default profile command {inner}"
    );
    ("osascript".to_string(), vec!["-e".to_string(), script])
}

/// Wraps a value as an AppleScript double-quoted string literal.
///
/// # Arguments
///
/// * `value` - The raw value to embed.
///
/// # Returns
///
/// The value with backslashes and double quotes escaped, wrapped in quotes.
fn applescript_quote(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Resumes a session by composing the command and launching the terminal.
///
/// # Arguments
///
/// * `launcher` - Spawner for the terminal process.
/// * `term` - The terminal to open the resume in.
/// * `cwd` - Working directory for the resumed session.
/// * `session_id` - The session to resume.
///
/// # Errors
///
/// When the launcher fails to spawn the terminal process.
pub fn launch_resume(
    launcher: &dyn Launcher,
    term: Terminal,
    cwd: &str,
    session_id: &str,
) -> anyhow::Result<()> {
    let command = resume_command(session_id);
    let (program, args) = build_invocation(term, cwd, &command);
    launcher.launch(&program, &args)
}
