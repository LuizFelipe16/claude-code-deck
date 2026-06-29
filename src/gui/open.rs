use crate::actions::resume::{self, Launcher, RealLauncher};
use crate::embed::launch::embed_args;

/// Opens a session's `claude` conversation in a new terminal window.
///
/// A live background agent is attached (`claude attach <short>`); an ended
/// session is resumed (`claude --resume <id>`). The command runs in the
/// session's working directory via the detected terminal (Terminal.app by
/// default, since the GUI is not itself running in a terminal).
///
/// # Arguments
///
/// * `is_alive` - Whether a live process backs the session.
/// * `job_short` - The job's short id, when known.
/// * `session_id` - The full conversation id.
/// * `cwd` - The session's working directory.
///
/// # Returns
///
/// `Ok` once the terminal was spawned, or an error message on failure.
pub(super) fn open_in_terminal(
    is_alive: bool,
    job_short: Option<&str>,
    session_id: &str,
    cwd: &str,
) -> Result<(), String> {
    let args = embed_args(is_alive, job_short, session_id);
    let command = format!("claude {}", args.join(" "));
    let term = resume::detect(None, false);
    let (program, argv) = resume::build_invocation(term, cwd, &command);
    RealLauncher
        .launch(&program, &argv)
        .map_err(|err| err.to_string())
}

/// Opens a directory in VS Code via its `code` CLI.
///
/// `code <dir>` reliably opens the folder (reusing or adding a window), unlike
/// `open -a "Visual Studio Code"`, which merely focuses an already-running VS
/// Code on whatever it had open. The `code` binary is resolved through the same
/// augmented PATH used for the embedded terminal, so it is found even from the
/// minimal PATH a Dock-launched app inherits.
///
/// # Arguments
///
/// * `cwd` - The directory to open.
///
/// # Returns
///
/// `Ok` once `code` was spawned, or an error message on failure.
pub(super) fn open_in_vscode(cwd: &str) -> Result<(), String> {
    let code = crate::embed::env::resolve("code");
    std::process::Command::new(&code)
        .arg(cwd)
        .env("PATH", crate::embed::env::shell_path())
        .spawn()
        .map(|_| ())
        .map_err(|err| err.to_string())
}
