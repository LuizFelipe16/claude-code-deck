use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::Path;

use crate::data::jobs::{self, Job, JobState};
use crate::data::live::{self, LiveSession, Liveness};
use crate::data::{time, title};

/// One session as shown on the board, merged from all data sources.
#[derive(Debug, Clone)]
pub struct Session {
    /// Unique conversation id, the merge key across sources.
    pub session_id: String,
    /// Display title derived via [`crate::data::title::derive_title`].
    pub title: String,
    /// Lifecycle state; foreground sessions map busy/idle onto this enum.
    pub state: JobState,
    /// Free-form progress line for the current state.
    pub detail: Option<String>,
    /// Original prompt that started the session.
    pub intent: Option<String>,
    /// Working directory of the session.
    pub cwd: Option<String>,
    /// Worktree branch, when the session runs in one.
    pub branch: Option<String>,
    /// Whether this is a foreground terminal session.
    pub is_foreground: bool,
    /// Whether a live process currently backs this session.
    pub is_alive: bool,
    /// Last update in epoch milliseconds, from either source.
    pub updated_at_ms: Option<u64>,
    /// Final result text, when the session finished.
    pub result: Option<String>,
    /// Short job id (the `~/.claude/jobs/<id>` directory name), when known.
    pub job_short: Option<String>,
}

/// Point-in-time view of every known session, ordered for display.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    /// Sessions ordered blocked → working → idle → done → failed →
    /// stopped → other, newest-updated first within each state.
    pub sessions: Vec<Session>,
}

/// Merges parsed jobs and live registry entries into an ordered snapshot.
///
/// Jobs and registry entries describing the same `session_id` collapse into
/// one [`Session`] (the job carries the state; the registry contributes
/// liveness). Registry-only entries become working/idle sessions; entries
/// whose pid is no longer alive are stale files and are omitted entirely.
/// Jobs without a `session_id` cannot be keyed and are skipped.
///
/// # Arguments
///
/// * `jobs` - Parsed background job states.
/// * `lives` - Parsed live-session registry entries.
/// * `liveness` - Probe deciding whether a registry pid is alive.
///
/// # Returns
///
/// The ordered [`Snapshot`].
pub fn merge(jobs: Vec<Job>, lives: Vec<LiveSession>, liveness: &dyn Liveness) -> Snapshot {
    let mut live_by_id: HashMap<String, LiveSession> = lives
        .into_iter()
        .filter_map(|l| l.session_id.clone().map(|id| (id, l)))
        .collect();
    let mut sessions = Vec::new();
    for job in jobs {
        let Some(session_id) = job.session_id.clone() else {
            continue;
        };
        let matched = live_by_id.remove(&session_id);
        sessions.push(job_session(session_id, job, matched, liveness));
    }
    for (session_id, entry) in live_by_id {
        if let Some(session) = live_only_session(session_id, entry, liveness) {
            sessions.push(session);
        }
    }
    sessions.sort_by_key(|s| (state_rank(s.state), Reverse(s.updated_at_ms.unwrap_or(0))));
    Snapshot { sessions }
}

/// Builds a [`Session`] from a job and its optional registry entry.
///
/// # Arguments
///
/// * `session_id` - Merge key of the session.
/// * `job` - Parsed job state, the authoritative source.
/// * `live` - Matching registry entry, when one exists.
/// * `liveness` - Probe deciding whether the registry pid is alive.
///
/// # Returns
///
/// The merged session.
fn job_session(
    session_id: String,
    job: Job,
    live: Option<LiveSession>,
    liveness: &dyn Liveness,
) -> Session {
    let is_alive = live
        .as_ref()
        .and_then(|l| l.pid)
        .map(|pid| liveness.is_alive(pid))
        .unwrap_or(false);
    let is_foreground = live
        .as_ref()
        .map(LiveSession::is_foreground)
        .unwrap_or(false);
    let status = live.as_ref().and_then(|l| l.status.as_deref());
    let state = match (is_alive, status) {
        (true, Some("busy")) => JobState::Working,
        (true, Some("waiting")) => JobState::Blocked,
        _ => job.state.unwrap_or(JobState::Other),
    };
    Session {
        session_id,
        title: title::derive_title(None, job.name.as_deref(), job.intent.as_deref()),
        state,
        detail: job.detail,
        intent: job.intent,
        cwd: job.cwd,
        branch: job.worktree_branch,
        is_foreground,
        is_alive,
        updated_at_ms: job
            .updated_at
            .as_deref()
            .and_then(time::parse_rfc3339_utc_ms),
        result: job.output.and_then(|o| o.result),
        job_short: job.daemon_short,
    }
}

/// Builds a [`Session`] from a registry entry that has no job state file.
///
/// # Arguments
///
/// * `session_id` - Merge key of the session.
/// * `entry` - Parsed registry entry.
/// * `liveness` - Probe deciding whether the entry's pid is alive.
///
/// # Returns
///
/// The session, or `None` when the entry has no pid or its process is gone
/// (a stale registry file).
fn live_only_session(
    session_id: String,
    entry: LiveSession,
    liveness: &dyn Liveness,
) -> Option<Session> {
    let pid = entry.pid?;
    if !liveness.is_alive(pid) {
        return None;
    }
    let state = match entry.status.as_deref() {
        Some("busy") => JobState::Working,
        Some("waiting") => JobState::Blocked,
        _ => JobState::Idle,
    };
    let role = if entry.is_foreground() {
        "foreground"
    } else {
        "background"
    };
    Some(Session {
        session_id,
        title: title::derive_title(None, entry.name.as_deref(), None),
        state,
        detail: Some(format!("{role} · pid {pid}")),
        intent: None,
        cwd: entry.cwd,
        branch: None,
        is_foreground: entry.kind.as_deref() == Some("fg"),
        is_alive: true,
        updated_at_ms: entry.updated_at,
        result: None,
        job_short: None,
    })
}

/// Maps a state to its display-order rank (lower sorts first).
///
/// # Arguments
///
/// * `state` - Session lifecycle state.
///
/// # Returns
///
/// Rank 0-6: blocked, working, idle, done, failed, stopped, other.
fn state_rank(state: JobState) -> u8 {
    match state {
        JobState::Blocked => 0,
        JobState::Working => 1,
        JobState::Idle => 2,
        JobState::Done => 3,
        JobState::Failed => 4,
        JobState::Stopped => 5,
        JobState::Other => 6,
    }
}

/// Scans both `~/.claude` data directories into a snapshot.
///
/// Unreadable directories, missing files and unparsable entries are all
/// skipped silently: a partial view must never become a crash.
///
/// # Arguments
///
/// * `jobs_dir` - Directory of background jobs (`~/.claude/jobs`).
/// * `sessions_dir` - Live-session registry (`~/.claude/sessions`).
/// * `liveness` - Probe deciding whether a registry pid is alive.
///
/// # Returns
///
/// The ordered [`Snapshot`]; empty when nothing could be read.
pub fn scan(jobs_dir: &Path, sessions_dir: &Path, liveness: &dyn Liveness) -> Snapshot {
    let mut parsed_jobs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(jobs_dir) {
        for entry in entries.flatten() {
            if let Ok(job) = jobs::parse_job(&entry.path().join("state.json")) {
                parsed_jobs.push(job);
            }
        }
    }
    let mut parsed_lives = Vec::new();
    if let Ok(entries) = std::fs::read_dir(sessions_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "json")
                && let Ok(session) = live::parse_live_session(&path)
            {
                parsed_lives.push(session);
            }
        }
    }
    merge(parsed_jobs, parsed_lives, liveness)
}
