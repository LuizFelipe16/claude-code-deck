use std::fs;
use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

/// One live Claude Code process as recorded in `~/.claude/sessions/<pid>.json`.
///
/// The registry covers both foreground terminals (`kind: "fg"`) and
/// background jobs (`kind: "bg"`). Every field is `Option` with
/// `#[serde(default)]` and unknown keys are ignored: the schema is
/// undocumented and drifts across Claude Code versions.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSession {
    /// Operating-system pid of the Claude Code process.
    #[serde(default)]
    pub pid: Option<i32>,
    /// Session id of the underlying conversation.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Working directory of the process.
    #[serde(default)]
    pub cwd: Option<String>,
    /// Process kind: "fg" for foreground terminals, "bg" for background jobs.
    #[serde(default)]
    pub kind: Option<String>,
    /// Short display name of the session.
    #[serde(default)]
    pub name: Option<String>,
    /// Agent template running the session (e.g. "claude").
    #[serde(default)]
    pub agent: Option<String>,
    /// Job id when the session belongs to a background job.
    #[serde(default)]
    pub job_id: Option<String>,
    /// Current activity status (e.g. "busy", "idle").
    #[serde(default)]
    pub status: Option<String>,
    /// Epoch-milliseconds timestamp of process start.
    #[serde(default)]
    pub started_at: Option<u64>,
    /// Epoch-milliseconds timestamp of the last registry update.
    #[serde(default)]
    pub updated_at: Option<u64>,
    /// Claude Code CLI version of the process.
    #[serde(default)]
    pub version: Option<String>,
}

impl LiveSession {
    /// Reports whether this session is a foreground terminal.
    ///
    /// # Returns
    ///
    /// `true` when `kind` is exactly `"fg"`; `false` for `"bg"`, unknown
    /// kinds, or a missing `kind` field.
    pub fn is_foreground(&self) -> bool {
        self.kind.as_deref() == Some("fg")
    }
}

/// Probe for whether an operating-system process is currently alive.
///
/// Abstracted as a trait so tests of higher-level modules can substitute a
/// fake instead of touching real pids.
pub trait Liveness {
    /// Reports whether the process with the given pid is currently alive.
    ///
    /// # Arguments
    ///
    /// * `pid` - Operating-system process id to probe.
    ///
    /// # Returns
    ///
    /// `true` when the process exists, `false` otherwise.
    fn is_alive(&self, pid: i32) -> bool;
}

/// Real [`Liveness`] implementation backed by `kill(pid, 0)` on Unix.
pub struct UnixLiveness;

impl Liveness for UnixLiveness {
    /// Probes process liveness with the null signal `kill(pid, 0)`.
    ///
    /// A return of 0 means the signal could be delivered, so the process is
    /// alive. An errno of EPERM also means alive: the process exists but is
    /// owned by another user, so delivery was denied rather than the pid not
    /// being found.
    ///
    /// # Arguments
    ///
    /// * `pid` - Operating-system process id to probe.
    ///
    /// # Returns
    ///
    /// `true` when the process exists (even if owned by another user),
    /// `false` otherwise.
    fn is_alive(&self, pid: i32) -> bool {
        let delivered = unsafe { libc::kill(pid, 0) } == 0;
        delivered || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }
}

/// Parses a live-session registry file into a [`LiveSession`].
///
/// # Arguments
///
/// * `path` - Path to a `~/.claude/sessions/<pid>.json` file.
///
/// # Returns
///
/// The parsed [`LiveSession`].
///
/// # Errors
///
/// Returns an error, annotated with the file path, when the file cannot be
/// read or its contents are not valid JSON for the tolerated schema.
pub fn parse_live_session(path: &Path) -> anyhow::Result<LiveSession> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("reading live session file {}", path.display()))?;
    serde_json::from_str(&raw)
        .with_context(|| format!("parsing live session file {}", path.display()))
}
