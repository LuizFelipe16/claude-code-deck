use std::fs;
use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

/// Lifecycle state of a Claude Code background job.
///
/// Parsed from the `state` key of `~/.claude/jobs/<id>/state.json`. The
/// schema is undocumented and drifts across Claude Code versions, so any
/// unrecognised value falls back to [`JobState::Other`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    /// The job is actively running.
    Working,
    /// The job is waiting on user input before it can continue.
    Blocked,
    /// The job finished successfully.
    Done,
    /// The job terminated with an error.
    Failed,
    /// The job was stopped by the user.
    Stopped,
    /// Never parsed from job files; reserved for foreground sessions, which
    /// a later module maps onto this enum.
    Idle,
    /// Catch-all for state values introduced by newer Claude Code versions.
    #[serde(other)]
    Other,
}

/// Final output block of a finished job.
///
/// The `output` key in state.json can be JSON `null` while the job is still
/// running; the surrounding `Option<JobOutput>` absorbs that.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobOutput {
    /// Human-readable result summary of the job.
    #[serde(default)]
    pub result: Option<String>,
}

/// One background job as recorded in `~/.claude/jobs/<id>/state.json`.
///
/// Every field is `Option` with `#[serde(default)]` and unknown keys are
/// ignored: the schema is undocumented and drifts across Claude Code
/// versions, so a missing or extra key must never fail the parse.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    /// Current lifecycle state of the job.
    #[serde(default)]
    pub state: Option<JobState>,
    /// Free-form progress description for the current state.
    #[serde(default)]
    pub detail: Option<String>,
    /// Coarse activity pace indicator (e.g. "blocked", "idle").
    #[serde(default)]
    pub tempo: Option<String>,
    /// Original user prompt that started the job.
    #[serde(default)]
    pub intent: Option<String>,
    /// Short display name of the job.
    #[serde(default)]
    pub name: Option<String>,
    /// How the name was assigned (e.g. "auto").
    #[serde(default)]
    pub name_source: Option<String>,
    /// Session id of the underlying Claude Code conversation.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Session id to use when resuming the job.
    #[serde(default)]
    pub resume_session_id: Option<String>,
    /// Short daemon identifier (session id prefix).
    #[serde(default)]
    pub daemon_short: Option<String>,
    /// Claude Code CLI version that ran the job.
    #[serde(default)]
    pub cli_version: Option<String>,
    /// Working directory the job runs in.
    #[serde(default)]
    pub cwd: Option<String>,
    /// Working directory the job was launched from.
    #[serde(default)]
    pub origin_cwd: Option<String>,
    /// RFC 3339 creation timestamp.
    #[serde(default)]
    pub created_at: Option<String>,
    /// RFC 3339 last-update timestamp.
    #[serde(default)]
    pub updated_at: Option<String>,
    /// RFC 3339 timestamp of the first terminal attach.
    #[serde(default)]
    pub first_terminal_at: Option<String>,
    /// Execution backend (e.g. "daemon").
    #[serde(default)]
    pub backend: Option<String>,
    /// Agent template the job was started with (e.g. "claude").
    #[serde(default)]
    pub template: Option<String>,
    /// Path of the transcript file scanned for links.
    #[serde(default)]
    pub link_scan_path: Option<String>,
    /// What the job needs from the user while blocked.
    #[serde(default)]
    pub needs: Option<String>,
    /// Reply suggested to unblock the job.
    #[serde(default)]
    pub suggested_reply: Option<String>,
    /// Absolute path of the git worktree the job runs in, if any.
    #[serde(default)]
    pub worktree_path: Option<String>,
    /// Branch checked out in the job's worktree, if any.
    #[serde(default)]
    pub worktree_branch: Option<String>,
    /// Final output of the job; JSON `null` until it finishes.
    #[serde(default)]
    pub output: Option<JobOutput>,
}

/// Parses a job state file into a [`Job`].
///
/// # Arguments
///
/// * `path` - Path to a `~/.claude/jobs/<id>/state.json` file.
///
/// # Returns
///
/// The parsed [`Job`].
///
/// # Errors
///
/// Returns an error, annotated with the file path, when the file cannot be
/// read or its contents are not valid JSON for the tolerated schema.
pub fn parse_job(path: &Path) -> anyhow::Result<Job> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("reading job state file {}", path.display()))?;
    serde_json::from_str(&raw).with_context(|| format!("parsing job state file {}", path.display()))
}
