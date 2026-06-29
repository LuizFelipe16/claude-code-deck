use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::Context;

/// The mechanism used to deliver a desktop notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelKind {
    /// The `terminal-notifier` CLI, when installed.
    TerminalNotifier,
    /// OSC 9 escape sequence written to the controlling terminal.
    Osc,
    /// `osascript` calling `display notification`, the universal fallback.
    Osascript,
}

/// Picks the notification channel for the given environment.
///
/// # Arguments
///
/// * `term_program` - Value of `$TERM_PROGRAM`, when set.
/// * `has_terminal_notifier` - Whether `terminal-notifier` is on `$PATH`.
///
/// # Returns
///
/// terminal-notifier when installed; else OSC for terminals known to render
/// OSC 9 (ghostty, kitty, iTerm.app, WezTerm); else osascript.
pub fn choose(term_program: Option<&str>, has_terminal_notifier: bool) -> ChannelKind {
    if has_terminal_notifier {
        return ChannelKind::TerminalNotifier;
    }
    match term_program {
        Some("ghostty" | "kitty" | "iTerm.app" | "WezTerm") => ChannelKind::Osc,
        _ => ChannelKind::Osascript,
    }
}

/// Detects the notification channel from the live environment.
///
/// # Returns
///
/// The [`ChannelKind`] chosen from `$TERM_PROGRAM` and a `$PATH` probe.
pub fn detect() -> ChannelKind {
    let term_program = std::env::var("TERM_PROGRAM").ok();
    choose(term_program.as_deref(), terminal_notifier_path().is_some())
}

/// Resolves an absolute path to `terminal-notifier`, if installed.
///
/// Checks `$PATH` first, then the common Homebrew/local install
/// directories — a GUI app launched from Finder gets a minimal `$PATH`
/// that excludes `/opt/homebrew/bin`, so those must be probed directly.
///
/// # Returns
///
/// The absolute path to the executable, or `None` when not found.
pub(crate) fn terminal_notifier_path() -> Option<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join("terminal-notifier");
            if is_executable(&candidate) {
                return Some(candidate);
            }
        }
    }
    [
        "/opt/homebrew/bin/terminal-notifier",
        "/usr/local/bin/terminal-notifier",
    ]
    .into_iter()
    .map(std::path::PathBuf::from)
    .find(|p| is_executable(p))
}

/// Reports whether `path` is an executable regular file.
///
/// # Arguments
///
/// * `path` - Candidate file path.
///
/// # Returns
///
/// `true` for an existing regular file with any execute bit set.
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

/// Runs external notification commands; mocked in tests.
pub trait CommandRunner {
    /// Runs `program` with `args` and reports success or failure.
    ///
    /// # Arguments
    ///
    /// * `program` - Program to execute.
    /// * `args` - Arguments to pass.
    ///
    /// # Errors
    ///
    /// When the program cannot be spawned or exits non-zero.
    fn run(&self, program: &str, args: &[String]) -> anyhow::Result<()>;
}

/// [`CommandRunner`] that really executes processes, silencing their stdio.
pub struct RealRunner;

impl CommandRunner for RealRunner {
    /// Executes the program with all stdio nulled and checks its exit status.
    ///
    /// # Arguments
    ///
    /// * `program` - Program to execute.
    /// * `args` - Arguments to pass.
    ///
    /// # Errors
    ///
    /// When spawning fails or the program exits non-zero.
    fn run(&self, program: &str, args: &[String]) -> anyhow::Result<()> {
        let status = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .with_context(|| format!("failed to spawn {program}"))?;
        anyhow::ensure!(status.success(), "{program} exited with {status}");
        Ok(())
    }
}

/// Sends desktop notifications over one fixed [`ChannelKind`].
pub struct Notifier {
    /// Delivery mechanism used by [`Notifier::send`].
    kind: ChannelKind,
    /// Executes external commands; a fake in tests.
    runner: Box<dyn CommandRunner + Send>,
    /// Optional path to a `-appIcon` image for the terminal-notifier channel.
    icon: Option<String>,
}

impl Notifier {
    /// Builds a notifier for the given channel and command runner.
    ///
    /// # Arguments
    ///
    /// * `kind` - Delivery mechanism to use.
    /// * `runner` - Executor for external commands.
    ///
    /// # Returns
    ///
    /// The notifier, with no custom icon.
    pub fn new(kind: ChannelKind, runner: Box<dyn CommandRunner + Send>) -> Self {
        Notifier {
            kind,
            runner,
            icon: None,
        }
    }

    /// Sets the `-appIcon` image used by the terminal-notifier channel.
    ///
    /// # Arguments
    ///
    /// * `icon` - Absolute path to a PNG, or `None` for the default icon.
    ///
    /// # Returns
    ///
    /// The notifier with the icon applied.
    pub fn with_icon(mut self, icon: Option<String>) -> Self {
        self.icon = icon;
        self
    }

    /// Delivers one notification over the configured channel.
    ///
    /// # Arguments
    ///
    /// * `title` - Notification title.
    /// * `body` - Notification body.
    ///
    /// # Errors
    ///
    /// When the underlying command or terminal write fails.
    pub fn send(&self, title: &str, body: &str) -> anyhow::Result<()> {
        match self.kind {
            ChannelKind::TerminalNotifier => {
                let program = terminal_notifier_path()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "terminal-notifier".to_string());
                let mut args = vec![
                    "-title".to_string(),
                    title.to_string(),
                    "-message".to_string(),
                    body.to_string(),
                    "-activate".to_string(),
                    "com.apple.Terminal".to_string(),
                    "-group".to_string(),
                    "claude-deck".to_string(),
                ];
                if let Some(icon) = &self.icon {
                    args.push("-appIcon".to_string());
                    args.push(icon.clone());
                }
                self.runner.run(&program, &args)
            }
            ChannelKind::Osascript => self.send_osascript(title, body),
            ChannelKind::Osc => self.send_osc(title, body),
        }
    }

    /// Sends via `osascript`, sanitizing inputs against escape injection.
    ///
    /// Rust debug-quoting approximates AppleScript string escaping; stripping
    /// backslashes first keeps crafted input from smuggling extra escapes.
    ///
    /// # Arguments
    ///
    /// * `title` - Notification title.
    /// * `body` - Notification body.
    ///
    /// # Errors
    ///
    /// When the runner reports a spawn failure or non-zero exit.
    fn send_osascript(&self, title: &str, body: &str) -> anyhow::Result<()> {
        let title = sanitize(title);
        let body = sanitize(body);
        let script = format!("display notification {body:?} with title {title:?}");
        self.runner.run("osascript", &["-e".to_string(), script])
    }

    /// Writes an OSC 9 notification sequence straight to `/dev/tty`.
    ///
    /// Falls back to the osascript path when the tty cannot be opened
    /// (e.g. no controlling terminal).
    ///
    /// # Arguments
    ///
    /// * `title` - Notification title.
    /// * `body` - Notification body.
    ///
    /// # Errors
    ///
    /// When writing to the tty fails, or the fallback command fails.
    fn send_osc(&self, title: &str, body: &str) -> anyhow::Result<()> {
        let Ok(mut tty) = OpenOptions::new().append(true).open("/dev/tty") else {
            return self.send_osascript(title, body);
        };
        let title = sanitize(title);
        let body = sanitize(body);
        write!(tty, "\x1b]9;{title}: {body}\x07").context("writing OSC 9 to /dev/tty")
    }
}

/// Strips the bytes that could break out of a notification payload.
///
/// Removes backslashes (osascript escape injection) plus ESC and BEL
/// (OSC sequence delimiters).
///
/// # Arguments
///
/// * `text` - Raw title or body text.
///
/// # Returns
///
/// The text with all `\\`, ESC and BEL characters removed.
fn sanitize(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\\' | '\x1b' | '\x07'))
        .collect()
}
