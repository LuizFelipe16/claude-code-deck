use crate::app::{Action, AppState, Input, PromptKind};

/// Handles an input event while an inline prompt is open.
///
/// Characters type into the buffer (so `q` does not quit), Backspace
/// deletes, Esc cancels and Enter commits. The delete confirmation ignores
/// the buffer and reacts to y/n only.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `input` - The input event to apply.
///
/// # Returns
///
/// `[SaveConfig]` after a successful commit, empty otherwise.
pub(crate) fn handle(app: &mut AppState, input: Input) -> Vec<Action> {
    let Some(kind) = app.prompt.as_ref().map(|p| p.kind) else {
        return Vec::new();
    };
    if kind == PromptKind::ConfirmDeleteSection {
        return confirm_delete(app, input);
    }
    match input {
        Input::Char(c) => {
            if let Some(prompt) = app.prompt.as_mut() {
                prompt.buffer.push(c);
            }
            Vec::new()
        }
        Input::Backspace => {
            if let Some(prompt) = app.prompt.as_mut() {
                prompt.buffer.pop();
            }
            Vec::new()
        }
        Input::Esc => {
            app.prompt = None;
            Vec::new()
        }
        Input::Enter => commit(app),
        _ => Vec::new(),
    }
}

/// Commits the open text prompt and closes it.
///
/// An effectively empty buffer just closes the prompt without touching the
/// config; otherwise the prompt's kind decides the config mutation.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
///
/// # Returns
///
/// `[SaveConfig]` after a config mutation, empty otherwise.
fn commit(app: &mut AppState) -> Vec<Action> {
    let Some(prompt) = app.prompt.take() else {
        return Vec::new();
    };
    if prompt.buffer.trim().is_empty() {
        return Vec::new();
    }
    let anchor = app.current_anchor();
    match prompt.kind {
        PromptKind::NewSection => {
            app.config.add_section(&prompt.buffer);
        }
        PromptKind::RenameSession => rename_session(app, &prompt.target, &prompt.buffer),
        PromptKind::RenameSection => {
            app.config.rename_section(&prompt.target, &prompt.buffer);
        }
        PromptKind::ConfirmDeleteSection => return Vec::new(),
    }
    if let Some(anchor) = anchor {
        app.restore_to(anchor);
    }
    vec![Action::SaveConfig]
}

/// Stores a title overlay and applies it to the snapshot immediately.
///
/// Only the overlayed title is updated in place; clearing an overlay takes
/// effect at the next rescan, when titles are re-derived.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `session_id` - Session to retitle.
/// * `title` - The new overlay title.
fn rename_session(app: &mut AppState, session_id: &str, title: &str) {
    app.config.set_title(session_id, title);
    if let Some(session) = app
        .snapshot
        .sessions
        .iter_mut()
        .find(|s| s.session_id == session_id)
    {
        session.title = title.to_string();
    }
}

/// Handles input for the section delete confirmation.
///
/// `y` deletes the section (its sessions fall back to the inbox) and asks
/// for a save; `n` or Esc just closes; everything else is ignored.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `input` - The input event to apply.
///
/// # Returns
///
/// `[SaveConfig]` after the deletion, empty otherwise.
fn confirm_delete(app: &mut AppState, input: Input) -> Vec<Action> {
    match input {
        Input::Char('y') => {
            let target = app.prompt.take().map(|p| p.target).unwrap_or_default();
            let anchor = app.current_anchor();
            app.config.delete_section(&target);
            match anchor {
                Some(anchor) => app.restore_to(anchor),
                None => app.select_first_session(),
            }
            vec![Action::SaveConfig]
        }
        Input::Char('n') | Input::Esc => {
            app.prompt = None;
            Vec::new()
        }
        _ => Vec::new(),
    }
}
