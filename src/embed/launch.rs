/// Builds the `claude` arguments to open a session in the embedded terminal.
///
/// A live background agent still owns its session, so `claude --resume`
/// refuses it; the correct entry is `claude attach <short-id>`, which
/// connects this terminal to the running agent. An ended session has no
/// owner and is reopened with `claude --resume <session-id>`. A live session
/// without a known short id (e.g. a foreground terminal) falls back to
/// resume as the best available option.
///
/// # Arguments
///
/// * `is_alive` - Whether a live process currently backs the session.
/// * `job_short` - The `~/.claude/jobs/<id>` short id, when known.
/// * `session_id` - The full conversation id.
///
/// # Returns
///
/// The argument vector to pass after the `claude` program name.
pub fn embed_args(is_alive: bool, job_short: Option<&str>, session_id: &str) -> Vec<String> {
    match job_short {
        Some(short) if is_alive && !short.is_empty() => {
            vec!["attach".to_string(), short.to_string()]
        }
        _ => vec!["--resume".to_string(), session_id.to_string()],
    }
}

/// Builds the `claude` arguments to open the background-agent view.
///
/// "Creating" a session means dispatching a background agent, since that is
/// what the board tracks: a plain interactive `claude` is a foreground session
/// that registers in neither `~/.claude/jobs` nor the live registry, so it
/// never appears. Opening `claude agents` lets the user dispatch an agent that
/// then shows up on the board as a job.
///
/// # Returns
///
/// The argument vector to pass after the `claude` program name.
pub fn agent_view_args() -> Vec<String> {
    vec!["agents".to_string()]
}

/// Wraps a `claude` invocation to run through the user's interactive login shell.
///
/// Shell functions, aliases, and version-manager shims for `claude` only exist
/// inside an interactive login shell (e.g., defined in `.zshrc` or `.bashrc`).
/// Directly exec'ing `claude` as a bare program bypasses the shell and fails to
/// find such definitions. This function wraps the command in `$SHELL -i -l -c
/// "..."`, reproducing what opening a real Terminal window already does.
///
/// # Arguments
///
/// * `shell` - The user's shell (typically from `$SHELL`).
/// * `args` - The arguments to pass after `claude`.
///
/// # Returns
///
/// A tuple of (program to exec, shell argument vector) that runs `claude` with
/// the given args through an interactive login shell.
pub fn shell_wrap(shell: &str, args: &[String]) -> (String, Vec<String>) {
    let command = std::iter::once("claude")
        .chain(args.iter().map(String::as_str))
        .map(crate::actions::resume::shell_quote)
        .collect::<Vec<_>>()
        .join(" ");
    (
        shell.to_string(),
        vec![
            "-i".to_string(),
            "-l".to_string(),
            "-c".to_string(),
            command,
        ],
    )
}
