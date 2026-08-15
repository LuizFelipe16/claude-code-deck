use crate::embed::launch::shell_wrap;
use crate::embed::pty::EmbeddedSession;
use crate::gui::{DeckApp, MAX_PANES};

/// What opening a session should do, given the currently visible panes.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum OpenAction {
    /// Already visible — give it focus.
    Focus,
    /// Room remains — add it as a new pane.
    Add,
    /// Panes are full — do nothing.
    Block,
}

/// Decides how [`open`] should treat `key` given the current `panes`.
///
/// # Arguments
///
/// * `panes` - The visible pane keys, left to right.
/// * `key` - The session key being opened.
///
/// # Returns
///
/// The [`OpenAction`] to take.
pub(super) fn open_action(panes: &[String], key: &str) -> OpenAction {
    if panes.iter().any(|k| k == key) {
        OpenAction::Focus
    } else if panes.len() >= MAX_PANES {
        OpenAction::Block
    } else {
        OpenAction::Add
    }
}

/// Removes `key` from `panes`, returning the pane that should take focus next.
///
/// # Arguments
///
/// * `panes` - The visible pane keys, mutated in place.
/// * `key` - The pane to remove.
///
/// # Returns
///
/// The remaining rightmost pane key, or `None` when none remain.
pub(super) fn drop_pane(panes: &mut Vec<String>, key: &str) -> Option<String> {
    panes.retain(|k| k != key);
    panes.last().cloned()
}

/// Formats an anyhow::Error with the full cause chain for display.
///
/// The alternate Display format `{:#}` ensures that anyhow prints the entire
/// cause chain joined by ": ", not just the outermost context message.
///
/// # Arguments
///
/// * `err` - The error whose cause chain to format.
///
/// # Returns
///
/// A user-facing error message with prefix and full cause chain.
pub(super) fn open_error_message(err: &anyhow::Error) -> String {
    format!("could not open: {err:#}")
}

/// Opens session `key` into a pane, spawning it if it isn't alive yet.
///
/// If the session is already shown it just takes focus; if there's room a new
/// pane is added on the right and focused; when the panes are full the call is
/// a no-op. A spawn failure is surfaced in the status line. A hidden session
/// keeps its state and is simply made visible again.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `key` - Stable identity of the session (its id, or `new:<dir>`).
/// * `args` - The `claude` arguments to spawn with, when not already alive.
/// * `cwd` - The working directory to spawn in.
pub(super) fn open(app: &mut DeckApp, key: String, args: Vec<String>, cwd: String) {
    match open_action(&app.panes, &key) {
        OpenAction::Block => {
            app.status = Some("Close a pane to open another".to_string());
        }
        OpenAction::Focus => {
            app.status = None;
            app.focused_pane = Some(key);
            app.focus_terminal = true;
        }
        OpenAction::Add => {
            if !app.sessions.contains_key(&key) {
                let ctx = app.ctx.clone();
                let wake = Box::new(move || ctx.request_repaint());
                let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
                let (program, shell_args) = shell_wrap(&shell, &args);
                match EmbeddedSession::spawn_with_waker(&program, &shell_args, &cwd, 30, 100, wake)
                {
                    Ok(session) => {
                        app.sessions.insert(key.clone(), session);
                    }
                    Err(err) => {
                        app.status = Some(open_error_message(&err));
                        return;
                    }
                }
            }
            app.status = None;
            app.panes.push(key.clone());
            app.focused_pane = Some(key);
            app.focus_terminal = true;
        }
    }
}

/// Closes pane `key`, keeping its session alive but hidden.
///
/// The session stays in `sessions` so it never loses state. When the closed
/// pane held focus, focus moves to a remaining pane; closing a non-focused pane
/// leaves the focus where it was.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `key` - The pane to close.
pub(super) fn close_pane(app: &mut DeckApp, key: &str) {
    app.status = None;
    let was_focused = app.focused_pane.as_deref() == Some(key);
    let remaining = drop_pane(&mut app.panes, key);
    if was_focused {
        app.focused_pane = remaining;
        if app.focused_pane.is_some() {
            app.focus_terminal = true;
        }
    }
}
