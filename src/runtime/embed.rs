use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{AppState, Mode};
use crate::embed::encode::encode_key;
use crate::embed::launch::{embed_args, shell_wrap};
use crate::embed::pty::EmbeddedSession;

/// Opens an embedded `claude --resume` terminal for the selected session.
///
/// Spawns in the session's working directory at a default size; the first
/// draw resizes it to the content pane. Without a selection it does nothing.
/// Failures surface as a status-bar notice and leave the board mode intact.
///
/// # Arguments
///
/// * `app` - Application state; its mode and notice may change.
///
/// # Returns
///
/// The spawned session, or `None` when nothing was opened.
pub(super) fn open(app: &mut AppState) -> Option<EmbeddedSession> {
    let session = app.selected_session()?;
    let cwd = session.cwd.clone().unwrap_or_default();
    let args = embed_args(
        session.is_alive,
        session.job_short.as_deref(),
        &session.session_id,
    );
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
    let (program, shell_args) = shell_wrap(&shell, &args);
    match EmbeddedSession::spawn(&program, &shell_args, &cwd, 24, 80) {
        Ok(embed) => {
            app.mode = Mode::Embedded;
            Some(embed)
        }
        Err(err) => {
            app.notice = Some(format!("could not open session: {err}"));
            None
        }
    }
}

/// Routes a key to the embedded terminal while it is open.
///
/// The reserved exit chord `Ctrl-]` closes the embed and returns to the
/// board; once the child has exited, any key closes it. Every other key is
/// encoded and forwarded to the pty.
///
/// # Arguments
///
/// * `embed` - The running embedded session.
/// * `app` - Application state; its mode flips back on close.
/// * `key` - The raw key event.
///
/// # Returns
///
/// `true` when the embed should close (caller drops the session).
pub(super) fn handle_key(embed: &mut EmbeddedSession, app: &mut AppState, key: KeyEvent) -> bool {
    if !embed.is_running() {
        app.mode = Mode::Board;
        return true;
    }
    if is_exit_chord(key) {
        app.mode = Mode::Board;
        return true;
    }
    let bytes = encode_key(key.code, key.modifiers);
    if !bytes.is_empty() {
        let _ = embed.send(&bytes);
    }
    false
}

/// Reports whether a key is the reserved embed-exit chord (`Ctrl-]`).
///
/// # Arguments
///
/// * `key` - The key event to test.
///
/// # Returns
///
/// `true` for Ctrl-].
fn is_exit_chord(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char(']')
}
