use crate::gui::embedding::{self, OpenAction};

/// Builds an owned key list from string slices.
///
/// # Arguments
///
/// * `list` - The pane keys.
///
/// # Returns
///
/// The keys as owned `String`s.
fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn open_action_adds_when_there_is_room() {
    assert_eq!(embedding::open_action(&keys(&[]), "a"), OpenAction::Add);
    assert_eq!(embedding::open_action(&keys(&["a"]), "b"), OpenAction::Add);
    assert_eq!(
        embedding::open_action(&keys(&["a", "b"]), "c"),
        OpenAction::Add
    );
    assert_eq!(
        embedding::open_action(&keys(&["a", "b", "c"]), "d"),
        OpenAction::Add
    );
}

#[test]
fn open_action_focuses_an_already_open_pane() {
    assert_eq!(
        embedding::open_action(&keys(&["a", "b"]), "a"),
        OpenAction::Focus
    );
    assert_eq!(
        embedding::open_action(&keys(&["a"]), "a"),
        OpenAction::Focus
    );
}

#[test]
fn open_action_blocks_when_panes_are_full() {
    assert_eq!(
        embedding::open_action(&keys(&["a", "b", "c", "d"]), "e"),
        OpenAction::Block
    );
}

#[test]
fn drop_pane_removes_and_refocuses_the_remaining() {
    let mut panes = keys(&["a", "b"]);
    assert_eq!(embedding::drop_pane(&mut panes, "b"), Some("a".to_string()));
    assert_eq!(panes, keys(&["a"]));
}

#[test]
fn drop_pane_removing_left_keeps_right_focused() {
    let mut panes = keys(&["a", "b"]);
    assert_eq!(embedding::drop_pane(&mut panes, "a"), Some("b".to_string()));
    assert_eq!(panes, keys(&["b"]));
}

#[test]
fn drop_pane_of_the_last_pane_yields_no_focus() {
    let mut panes = keys(&["a"]);
    assert_eq!(embedding::drop_pane(&mut panes, "a"), None);
    assert!(panes.is_empty());
}

#[test]
fn open_error_message_includes_the_full_cause_chain() {
    let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "No such file or directory");
    let err = anyhow::Error::new(io_err).context("spawning command");
    let msg = embedding::open_error_message(&err);
    assert!(msg.contains("spawning command"), "message was: {msg}");
    assert!(
        msg.contains("No such file or directory"),
        "message was: {msg}"
    );
}
