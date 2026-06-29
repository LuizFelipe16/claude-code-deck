use crate::app::tests::helpers::snapshot;
use crate::app::{Action, AppState, Input, PromptKind};

/// Builds an app with sections inbox/alpha and sessions a,b in the inbox.
fn app_with_alpha() -> AppState {
    let mut app = AppState::new();
    app.config.add_section("Alpha");
    app.set_snapshot(snapshot(&["a", "b"]));
    app
}

/// Types every character of `text` into the open prompt.
fn type_text(app: &mut AppState, text: &str) {
    for c in text.chars() {
        app.update(Input::Char(c));
    }
}

/// Creating a section keeps the cursor on the same session.
///
/// The new section's header is inserted above the list, shifting row
/// indices; without re-anchoring the cursor would silently jump onto a
/// header and break the next session-targeted action (e.g. rename).
#[test]
fn new_section_keeps_cursor_on_session() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a", "b", "c"]));
    app.update(Input::Char('j'));
    assert_eq!(app.selected_session().unwrap().session_id, "b");
    app.update(Input::Char('s'));
    type_text(&mut app, "Work");
    app.update(Input::Enter);
    assert_eq!(app.selected_session().unwrap().session_id, "b");
}

/// `s` opens the new-section prompt and `q` types instead of quitting.
#[test]
fn s_opens_prompt_and_q_types_not_quits() {
    let mut app = AppState::new();
    assert!(app.update(Input::Char('s')).is_empty());
    assert!(app.update(Input::Char('q')).is_empty());
    let prompt = app.prompt.as_ref().expect("prompt open");
    assert_eq!(prompt.kind, PromptKind::NewSection);
    assert_eq!(prompt.buffer, "q");
}

/// Typing a name and pressing Enter adds the section and saves.
#[test]
fn new_section_commit_flow() {
    let mut app = AppState::new();
    app.update(Input::Char('s'));
    type_text(&mut app, "Work");
    let actions = app.update(Input::Enter);
    assert_eq!(actions, vec![Action::SaveConfig]);
    assert!(app.prompt.is_none());
    assert!(
        app.config
            .sections
            .iter()
            .any(|s| s.id == "work" && s.name == "Work")
    );
}

/// Renaming a session overlays the title in config and snapshot at once.
#[test]
fn rename_session_applies_overlay_immediately() {
    let mut app = app_with_alpha();
    app.update(Input::Char('r'));
    let prompt = app.prompt.as_ref().expect("prompt open");
    assert_eq!(prompt.kind, PromptKind::RenameSession);
    assert_eq!(prompt.buffer, "a");
    assert_eq!(prompt.target, "a");
    app.update(Input::Backspace);
    type_text(&mut app, "deploy fix");
    let actions = app.update(Input::Enter);
    assert_eq!(actions, vec![Action::SaveConfig]);
    assert_eq!(app.config.titles.get("a").unwrap(), "deploy fix");
    assert_eq!(app.selected_session().unwrap().title, "deploy fix");
    app.set_snapshot(snapshot(&["a", "b"]));
    assert_eq!(app.selected_session().unwrap().title, "deploy fix");
}

/// Renaming the selected session's section keeps the id and saves.
#[test]
fn rename_section_flow() {
    let mut app = app_with_alpha();
    app.update(Input::Char('e'));
    let prompt = app.prompt.as_ref().expect("prompt open");
    assert_eq!(prompt.kind, PromptKind::RenameSection);
    assert_eq!(prompt.buffer, "Inbox");
    assert_eq!(prompt.target, "inbox");
    for _ in 0..5 {
        app.update(Input::Backspace);
    }
    type_text(&mut app, "Today");
    let actions = app.update(Input::Enter);
    assert_eq!(actions, vec![Action::SaveConfig]);
    assert_eq!(app.config.sections[0].id, "inbox");
    assert_eq!(app.config.sections[0].name, "Today");
}

/// Deleting a section asks y/n; y drops it and sessions fall back to inbox.
#[test]
fn delete_section_confirm_flow() {
    let mut app = app_with_alpha();
    app.update(Input::Char('j'));
    app.update(Input::Char('J'));
    assert_eq!(app.config.section_of("b"), "alpha");
    app.update(Input::Char('d'));
    assert_eq!(
        app.prompt.as_ref().map(|p| p.kind),
        Some(PromptKind::ConfirmDeleteSection)
    );
    assert!(app.update(Input::Char('n')).is_empty());
    assert!(app.prompt.is_none());
    assert!(app.config.sections.iter().any(|s| s.id == "alpha"));
    app.update(Input::Char('d'));
    let actions = app.update(Input::Char('y'));
    assert_eq!(actions, vec![Action::SaveConfig]);
    assert!(app.prompt.is_none());
    assert!(app.config.sections.iter().all(|s| s.id != "alpha"));
    assert_eq!(app.config.section_of("b"), "inbox");
    assert_eq!(app.selected_session().unwrap().session_id, "b");
}

/// `d` does nothing when the selection sits in the built-in inbox.
#[test]
fn delete_inbox_is_noop() {
    let mut app = app_with_alpha();
    app.update(Input::Char('d'));
    assert!(app.prompt.is_none());
}

/// Esc closes the prompt without committing anything.
#[test]
fn esc_cancels_prompt() {
    let mut app = AppState::new();
    app.update(Input::Char('s'));
    app.update(Input::Char('x'));
    assert!(app.update(Input::Esc).is_empty());
    assert!(app.prompt.is_none());
    assert_eq!(app.config.sections.len(), 1);
}

/// Enter on an empty buffer closes the prompt and skips the save.
#[test]
fn empty_buffer_enter_closes_without_save() {
    let mut app = AppState::new();
    app.update(Input::Char('s'));
    let actions = app.update(Input::Enter);
    assert!(actions.is_empty());
    assert!(app.prompt.is_none());
    assert_eq!(app.config.sections.len(), 1);
}
