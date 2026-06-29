use crate::app::{AppState, Prompt, PromptKind};
use crate::config::model::Config;

/// Opens the prompt asking for a new section name.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
pub(crate) fn new_section(app: &mut AppState) {
    open(app, PromptKind::NewSection, String::new(), String::new());
}

/// Opens the rename prompt for the selected session, title prefilled.
///
/// Without a visible selection nothing opens.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
pub(crate) fn rename_session(app: &mut AppState) {
    if let Some(session) = app.selected_session() {
        let buffer = session.title.clone();
        let target = session.session_id.clone();
        open(app, PromptKind::RenameSession, buffer, target);
    }
}

/// Opens the rename prompt for the selection's section, name prefilled.
///
/// Without a visible selection nothing opens.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
pub(crate) fn rename_section(app: &mut AppState) {
    let Some(section_id) = app.selected_section_id() else {
        return;
    };
    let name = section_name(app, &section_id);
    open(app, PromptKind::RenameSection, name, section_id);
}

/// Opens the delete confirmation for the selection's section.
///
/// Deleting the built-in inbox is a no-op: no prompt opens.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
pub(crate) fn delete_section(app: &mut AppState) {
    let Some(section_id) = app.selected_section_id() else {
        return;
    };
    if section_id == Config::INBOX_ID {
        return;
    }
    open(
        app,
        PromptKind::ConfirmDeleteSection,
        String::new(),
        section_id,
    );
}

/// Opens an inline prompt of the given kind.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `kind` - What the prompt asks for.
/// * `buffer` - Prefilled text, empty for fresh input.
/// * `target` - Session or section id acted on, empty for `NewSection`.
fn open(app: &mut AppState, kind: PromptKind, buffer: String, target: String) {
    app.prompt = Some(Prompt {
        kind,
        buffer,
        target,
    });
}

/// Looks up a section's display name by id.
///
/// # Arguments
///
/// * `app` - The application state to inspect.
/// * `section_id` - Id of the section.
///
/// # Returns
///
/// The display name, or the empty string for an unknown id.
fn section_name(app: &AppState, section_id: &str) -> String {
    app.config
        .sections
        .iter()
        .find(|s| s.id == section_id)
        .map(|s| s.name.clone())
        .unwrap_or_default()
}
