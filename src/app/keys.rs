use crate::app::{Action, Anchor, AppState, Focus, Input, open};

/// Handles an input event while no prompt is open.
///
/// The help overlay intercepts first: `?` toggles it and, while it is open,
/// any key dismisses it without acting. Otherwise `q` quits, Tab toggles
/// focus, Enter resumes the selection and `y` copies its id; j/k and the
/// arrows navigate per focus; the remaining section commands only apply
/// while the sidebar has focus.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `input` - The input event to apply.
///
/// # Returns
///
/// Side effects for the event loop; empty for pure state changes.
pub(crate) fn handle(app: &mut AppState, input: Input) -> Vec<Action> {
    if app.help_open {
        app.help_open = false;
        return Vec::new();
    }
    if input == Input::Char('?') {
        app.help_open = true;
        return Vec::new();
    }
    match input {
        Input::Char('q') => vec![Action::Quit],
        Input::Enter => vec![Action::OpenEmbed],
        Input::Char('o') => vec![Action::Resume],
        Input::Char('y') => vec![Action::CopyId],
        Input::Tab => {
            app.focus = match app.focus {
                Focus::Sidebar => Focus::Content,
                Focus::Content => Focus::Sidebar,
            };
            Vec::new()
        }
        Input::Char('j') | Input::Down => {
            move_down(app);
            Vec::new()
        }
        Input::Char('k') | Input::Up => {
            move_up(app);
            Vec::new()
        }
        _ if app.focus == Focus::Sidebar => sidebar_command(app, input),
        _ => Vec::new(),
    }
}

/// Dispatches the sidebar-only section commands.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `input` - The input event to apply.
///
/// # Returns
///
/// Side effects for the event loop; empty for pure state changes.
fn sidebar_command(app: &mut AppState, input: Input) -> Vec<Action> {
    match input {
        Input::Char('J') => move_section(app, 1),
        Input::Char('K') => move_section(app, -1),
        Input::Char(' ') => {
            toggle_collapse(app);
            Vec::new()
        }
        Input::Char('s') => {
            open::new_section(app);
            Vec::new()
        }
        Input::Char('r') => {
            open::rename_session(app);
            Vec::new()
        }
        Input::Char('e') => {
            open::rename_section(app);
            Vec::new()
        }
        Input::Char('d') => {
            open::delete_section(app);
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// Moves the cursor down a row or scrolls the content, per focus.
///
/// In the sidebar the cursor walks every row — section headers and visible
/// sessions alike — so any section can be targeted.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
fn move_down(app: &mut AppState) {
    match app.focus {
        Focus::Sidebar => {
            let max = app.nav_rows().len().saturating_sub(1);
            if app.selected < max {
                app.selected += 1;
                app.content_scroll = 0;
            }
        }
        Focus::Content => app.content_scroll = app.content_scroll.saturating_add(1),
    }
}

/// Moves the cursor up a row or scrolls the content, per focus.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
fn move_up(app: &mut AppState) {
    match app.focus {
        Focus::Sidebar => {
            if app.selected > 0 {
                app.selected -= 1;
                app.content_scroll = 0;
            }
        }
        Focus::Content => app.content_scroll = app.content_scroll.saturating_sub(1),
    }
}

/// Reassigns the selected session `delta` sections along the config order.
///
/// The target clamps at the first and last section; the selection follows
/// the session to its new visible position.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `delta` - +1 for the next section, -1 for the previous.
///
/// # Returns
///
/// `[SaveConfig]` when the assignment changed, empty otherwise.
fn move_section(app: &mut AppState, delta: isize) -> Vec<Action> {
    let Some(session) = app.selected_session() else {
        return Vec::new();
    };
    let session_id = session.session_id.clone();
    let current = app.config.section_of(&session_id).to_string();
    let order = app.config.display_order();
    let Some(position) = order.iter().position(|s| s.id == current) else {
        return Vec::new();
    };
    if order.len() < 2 {
        return Vec::new();
    }
    let count = order.len() as isize;
    let target = (position as isize + delta).rem_euclid(count) as usize;
    let target_id = order[target].id.clone();
    app.config.assign(&session_id, &target_id);
    app.restore_to(Anchor::Session(session_id));
    vec![Action::SaveConfig]
}

/// Toggles the fold state of the section the cursor is in.
///
/// Works whether the cursor is on a section header or on one of its
/// sessions, so empty sections fold and folded sections re-expand. The
/// cursor moves to the section's header afterwards, so repeated Space
/// presses fold and unfold the same section in place.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
fn toggle_collapse(app: &mut AppState) {
    let Some(section_id) = app.selected_section_id() else {
        return;
    };
    if !app.collapsed.remove(&section_id) {
        app.collapsed.insert(section_id.clone());
    }
    app.restore_to(Anchor::Header(section_id));
}
