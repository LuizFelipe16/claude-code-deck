use std::collections::BTreeSet;

use crate::gui::pending::{self, Pending};

/// Builds a `(id, cwd, updated_at_ms)` row for the candidate list.
///
/// # Arguments
///
/// * `id` - The session id.
/// * `cwd` - The working directory.
/// * `updated` - The update timestamp in ms.
///
/// # Returns
///
/// The candidate tuple.
fn row(id: &str, cwd: &str, updated: u64) -> (String, Option<String>, Option<u64>) {
    (id.to_string(), Some(cwd.to_string()), Some(updated))
}

/// Builds a pending marker over the given seen ids and cwd.
///
/// # Arguments
///
/// * `seen` - Ids present before the spawn.
/// * `cwd` - The created session's working directory.
///
/// # Returns
///
/// The [`Pending`] marker.
fn marker(seen: &[&str], cwd: &str) -> Pending {
    Pending {
        seen: seen.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>(),
        cwd: cwd.to_string(),
    }
}

#[test]
fn picks_the_unseen_session_in_the_cwd() {
    let sessions = [row("old", "/work", 10), row("new", "/work", 20)];
    let got = pending::newly_created(&sessions, &marker(&["old"], "/work"));
    assert_eq!(got, Some("new".to_string()));
}

#[test]
fn ignores_a_different_cwd() {
    let sessions = [row("new", "/elsewhere", 20)];
    let got = pending::newly_created(&sessions, &marker(&[], "/work"));
    assert_eq!(got, None);
}

#[test]
fn ignores_already_seen_ids() {
    let sessions = [row("old", "/work", 99)];
    let got = pending::newly_created(&sessions, &marker(&["old"], "/work"));
    assert_eq!(got, None);
}

#[test]
fn picks_the_newest_among_several_new() {
    let sessions = [row("a", "/work", 30), row("b", "/work", 50)];
    let got = pending::newly_created(&sessions, &marker(&[], "/work"));
    assert_eq!(got, Some("b".to_string()));
}

#[test]
fn none_when_nothing_new_yet() {
    let sessions: [(String, Option<String>, Option<u64>); 0] = [];
    let got = pending::newly_created(&sessions, &marker(&["old"], "/work"));
    assert_eq!(got, None);
}
