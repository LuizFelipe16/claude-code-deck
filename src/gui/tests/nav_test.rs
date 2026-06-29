use std::collections::BTreeSet;

use crate::config::model::{Config, Section};
use crate::gui::nav::{self, Dir};

/// Builds a config with the given extra sections and session assignments.
///
/// # Arguments
///
/// * `sections` - `(id, name)` pairs appended after the built-in Inbox.
/// * `assignments` - `(session_id, section_id)` pairs to assign.
///
/// # Returns
///
/// The assembled [`Config`].
fn config_with(sections: &[(&str, &str)], assignments: &[(&str, &str)]) -> Config {
    let mut config = Config::default();
    for (id, name) in sections {
        config.sections.push(Section {
            id: id.to_string(),
            name: name.to_string(),
        });
    }
    for (session, section) in assignments {
        config.assign(session, section);
    }
    config
}

/// Owns a `Vec<String>` of the given ids for slice arguments.
///
/// # Arguments
///
/// * `ids` - The session ids.
///
/// # Returns
///
/// The ids as owned strings.
fn ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

#[test]
fn visible_order_groups_by_section_then_inbox() {
    let config = config_with(&[("work", "Work")], &[("a", "work"), ("c", "work")]);
    let order = nav::visible_order(&config, &ids(&["a", "b", "c"]), &BTreeSet::new());
    assert_eq!(order, ids(&["a", "c", "b"]));
}

#[test]
fn visible_order_skips_folded_sections() {
    let config = config_with(&[("work", "Work")], &[("a", "work"), ("c", "work")]);
    let mut folded = BTreeSet::new();
    folded.insert("work".to_string());
    let order = nav::visible_order(&config, &ids(&["a", "b", "c"]), &folded);
    assert_eq!(order, ids(&["b"]));
}

#[test]
fn step_moves_down_and_up_within_bounds() {
    let order = ids(&["a", "c", "b"]);
    assert_eq!(
        nav::step(&order, Some("a"), Dir::Down),
        Some("c".to_string())
    );
    assert_eq!(nav::step(&order, Some("c"), Dir::Up), Some("a".to_string()));
}

#[test]
fn step_clamps_at_both_ends() {
    let order = ids(&["a", "c", "b"]);
    assert_eq!(nav::step(&order, Some("a"), Dir::Up), Some("a".to_string()));
    assert_eq!(
        nav::step(&order, Some("b"), Dir::Down),
        Some("b".to_string())
    );
}

#[test]
fn step_with_no_selection_picks_first() {
    let order = ids(&["a", "c", "b"]);
    assert_eq!(nav::step(&order, None, Dir::Down), Some("a".to_string()));
    assert_eq!(nav::step(&order, None, Dir::Up), Some("a".to_string()));
}

#[test]
fn step_on_empty_order_is_none() {
    assert_eq!(nav::step(&[], None, Dir::Down), None);
}
