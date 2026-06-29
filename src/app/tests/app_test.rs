use crate::app::tests::helpers::snapshot;
use crate::app::{Action, AppState, Focus, Input};

/// Builds an app with sections inbox/alpha/beta and sessions a,b,c in inbox.
fn app_with_sections() -> AppState {
    let mut app = AppState::new();
    app.config.add_section("Alpha");
    app.config.add_section("Beta");
    app.set_snapshot(snapshot(&["a", "b", "c"]));
    app
}

/// Pressing q requests Quit.
#[test]
fn quit_on_q() {
    let mut app = AppState::new();
    assert_eq!(app.update(Input::Char('q')), vec![Action::Quit]);
}

/// j/k and arrows move the cursor over headers and sessions, clamping.
#[test]
fn selection_moves_and_clamps() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a", "b", "c"]));
    // Rows: inbox header (0), a (1), b (2), c (3); cursor starts on a.
    assert_eq!(app.selected_session().unwrap().session_id, "a");
    app.update(Input::Char('k'));
    assert!(app.on_header());
    assert_eq!(app.selected, 0);
    app.update(Input::Char('k'));
    assert_eq!(app.selected, 0);
    app.update(Input::Char('j'));
    app.update(Input::Down);
    app.update(Input::Down);
    assert_eq!(app.selected_session().unwrap().session_id, "c");
    app.update(Input::Char('j'));
    assert_eq!(app.selected_session().unwrap().session_id, "c");
    app.update(Input::Up);
    assert_eq!(app.selected_session().unwrap().session_id, "b");
}

/// A rescan keeps the cursor on the same session id.
#[test]
fn tick_replaces_snapshot_preserving_selection_by_id() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a", "b", "c"]));
    app.update(Input::Char('j'));
    assert_eq!(app.selected_session().unwrap().session_id, "b");
    app.set_snapshot(snapshot(&["b", "c", "a"]));
    assert_eq!(app.selected_session().unwrap().session_id, "b");
}

/// When the selected session disappears the cursor clamps to a valid row.
#[test]
fn vanished_selection_clamps() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a", "b", "c"]));
    app.update(Input::Char('j'));
    app.update(Input::Char('j'));
    app.set_snapshot(snapshot(&["a"]));
    assert_eq!(app.selected_session().unwrap().session_id, "a");
}

/// Tab toggles focus between sidebar and content.
#[test]
fn tab_toggles_focus() {
    let mut app = AppState::new();
    assert_eq!(app.focus, Focus::Sidebar);
    app.update(Input::Tab);
    assert_eq!(app.focus, Focus::Content);
    app.update(Input::Tab);
    assert_eq!(app.focus, Focus::Sidebar);
}

/// With content focused, j/k scroll the pane instead of moving selection.
#[test]
fn content_scroll_when_content_focused() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a", "b"]));
    app.update(Input::Tab);
    app.update(Input::Char('j'));
    app.update(Input::Char('j'));
    app.update(Input::Char('k'));
    assert_eq!(app.content_scroll, 1);
    assert_eq!(app.selected_session().unwrap().session_id, "a");
    app.update(Input::Char('k'));
    app.update(Input::Char('k'));
    assert_eq!(app.content_scroll, 0);
}

/// Moving the selection resets the content scroll.
#[test]
fn selection_change_resets_scroll() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a", "b"]));
    app.update(Input::Tab);
    app.update(Input::Char('j'));
    app.update(Input::Tab);
    app.update(Input::Char('j'));
    assert_eq!(app.content_scroll, 0);
    assert_eq!(app.selected_session().unwrap().session_id, "b");
}

/// An empty snapshot has no selected session and ignores navigation.
#[test]
fn empty_snapshot_is_safe() {
    let mut app = AppState::new();
    assert!(app.selected_session().is_none());
    app.update(Input::Char('j'));
    assert_eq!(app.selected, 0);
}

/// J reassigns the selected session to the next section and saves.
#[test]
#[allow(non_snake_case)]
fn J_moves_to_next_section_and_saves() {
    let mut app = app_with_sections();
    app.update(Input::Char('j'));
    let actions = app.update(Input::Char('J'));
    assert_eq!(actions, vec![Action::SaveConfig]);
    assert_eq!(app.config.section_of("b"), "alpha");
    assert_eq!(app.selected_session().unwrap().session_id, "b");
}

/// K moves the session to the previous section in display order (Inbox last).
#[test]
#[allow(non_snake_case)]
fn K_moves_back() {
    let mut app = app_with_sections();
    app.update(Input::Char('j'));
    let actions = app.update(Input::Char('K'));
    assert_eq!(actions, vec![Action::SaveConfig]);
    assert_eq!(app.config.section_of("b"), "beta");
    assert_eq!(app.selected_session().unwrap().session_id, "b");
    app.update(Input::Char('J'));
    assert_eq!(app.config.section_of("b"), "inbox");
}

/// Collapsing a section hides its sessions from the visible list.
#[test]
fn collapsed_section_skipped_in_navigation() {
    let mut app = app_with_sections();
    app.update(Input::Char('J'));
    assert_eq!(app.config.section_of("a"), "alpha");
    app.update(Input::Char(' '));
    assert!(app.collapsed.contains("alpha"));
    assert!(app.on_header());
    let visible: Vec<&str> = app
        .visible_sessions()
        .iter()
        .map(|s| s.session_id.as_str())
        .collect();
    assert!(!visible.contains(&"a"));
    assert!(visible.contains(&"b"));
}

/// `?` opens help and the next key dismisses it without navigating.
#[test]
fn help_toggle_opens_and_any_key_closes() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a", "b", "c"]));
    let before = app.selected;
    assert!(app.update(Input::Char('?')).is_empty());
    assert!(app.help_open);
    assert!(app.update(Input::Char('j')).is_empty());
    assert!(!app.help_open);
    assert_eq!(app.selected, before);
}

/// Enter requests opening the selected session as an embedded terminal.
#[test]
fn enter_returns_open_embed_action() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a"]));
    assert_eq!(app.update(Input::Enter), vec![Action::OpenEmbed]);
}

/// `o` requests resuming the selected session in an external terminal.
#[test]
fn o_returns_resume_action() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a"]));
    assert_eq!(app.update(Input::Char('o')), vec![Action::Resume]);
}

/// `y` requests copying the selected session id.
#[test]
fn y_returns_copyid_action() {
    let mut app = AppState::new();
    app.set_snapshot(snapshot(&["a"]));
    assert_eq!(app.update(Input::Char('y')), vec![Action::CopyId]);
}

/// Space folds the cursor's section and unfolds it in place on a re-press.
#[test]
fn space_toggles_collapse_and_keeps_valid_selection() {
    let mut app = app_with_sections();
    app.update(Input::Char(' '));
    assert!(app.collapsed.contains("inbox"));
    assert!(app.on_header());
    app.update(Input::Char(' '));
    assert!(!app.collapsed.contains("inbox"));
    assert!(app.on_header());
}

/// The cursor can rest on an empty section's header and fold/unfold it.
#[test]
fn empty_section_folds_via_header() {
    let mut app = app_with_sections();
    app.update(Input::Char('k'));
    app.update(Input::Char('k'));
    app.update(Input::Char('k'));
    assert!(app.on_header());
    let section = app.selected_section_id().unwrap();
    app.update(Input::Char(' '));
    assert!(app.collapsed.contains(&section));
    app.update(Input::Char(' '));
    assert!(!app.collapsed.contains(&section));
}
