use crate::gui::terminal::pane_id;

#[test]
fn pane_id_is_stable_for_a_key() {
    assert_eq!(pane_id("session-a"), pane_id("session-a"));
    assert_eq!(pane_id("new:/tmp/x"), pane_id("new:/tmp/x"));
}

#[test]
fn pane_id_differs_across_keys() {
    assert_ne!(pane_id("session-a"), pane_id("session-b"));
    assert_ne!(pane_id("new:/tmp/x"), pane_id("new:/tmp/y"));
}
