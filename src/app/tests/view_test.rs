use std::collections::BTreeSet;

use crate::app::tests::helpers::{session_in_state, snapshot};
use crate::app::view::{self, Row};
use crate::config::model::Config;
use crate::data::jobs::JobState;
use crate::data::snapshot::Snapshot;

/// Collects the section ids of all header rows, in order.
fn header_ids<'a>(rows: &[Row<'a>]) -> Vec<&'a str> {
    rows.iter()
        .filter_map(|row| match row {
            Row::Header { section_id, .. } => Some(*section_id),
            _ => None,
        })
        .collect()
}

/// Collects the session ids rendered under one section header.
fn sessions_under<'a>(rows: &[Row<'a>], wanted: &str) -> Vec<&'a str> {
    let mut inside = false;
    let mut ids = Vec::new();
    for row in rows {
        match row {
            Row::Header { section_id, .. } => inside = *section_id == wanted,
            Row::Session { session, .. } => {
                if inside {
                    ids.push(session.session_id.as_str());
                }
            }
        }
    }
    ids
}

/// Finds the count shown on a section's header row.
fn header_count(rows: &[Row], wanted: &str) -> usize {
    rows.iter()
        .find_map(|row| match row {
            Row::Header {
                section_id, count, ..
            } if *section_id == wanted => Some(*count),
            _ => None,
        })
        .expect("header present")
}

/// Headers render user sections first in creation order, Inbox last.
#[test]
fn sections_render_user_first_inbox_last() {
    let mut config = Config::default();
    config.add_section("Alpha");
    config.add_section("Beta");
    config.assign("s2", "beta");
    config.assign("s3", "alpha");
    let snap = snapshot(&["s1", "s2", "s3"]);
    let rows = view::rows(&snap, &config, &BTreeSet::new());
    assert_eq!(header_ids(&rows), vec!["alpha", "beta", "inbox"]);
    assert_eq!(sessions_under(&rows, "alpha"), vec!["s3"]);
    assert_eq!(sessions_under(&rows, "beta"), vec!["s2"]);
}

/// Sessions without an assignment land under the inbox header.
#[test]
fn inbox_holds_unassigned() {
    let mut config = Config::default();
    config.add_section("Alpha");
    config.assign("s2", "alpha");
    let snap = snapshot(&["s1", "s2"]);
    let rows = view::rows(&snap, &config, &BTreeSet::new());
    assert_eq!(sessions_under(&rows, "inbox"), vec!["s1"]);
    assert_eq!(header_count(&rows, "inbox"), 1);
}

/// Within a section, the snapshot's blocked-first order is preserved.
#[test]
fn blocked_bubbles_within_section() {
    let mut config = Config::default();
    config.add_section("Alpha");
    config.assign("hot", "alpha");
    config.assign("cold", "alpha");
    let snap = Snapshot {
        sessions: vec![
            session_in_state("hot", JobState::Blocked),
            session_in_state("other", JobState::Done),
            session_in_state("cold", JobState::Done),
        ],
    };
    let rows = view::rows(&snap, &config, &BTreeSet::new());
    assert_eq!(sessions_under(&rows, "alpha"), vec!["hot", "cold"]);
}

/// A collapsed section keeps its header and count but hides its sessions.
#[test]
fn collapsed_section_hides_sessions() {
    let mut config = Config::default();
    config.add_section("Alpha");
    config.assign("s2", "alpha");
    let snap = snapshot(&["s1", "s2"]);
    let collapsed = BTreeSet::from(["alpha".to_string()]);
    let rows = view::rows(&snap, &config, &collapsed);
    assert_eq!(sessions_under(&rows, "alpha"), Vec::<&str>::new());
    assert_eq!(header_count(&rows, "alpha"), 1);
    assert!(rows.iter().any(|row| matches!(
        row,
        Row::Header {
            section_id: "alpha",
            collapsed: true,
            ..
        }
    )));
}

/// Session indices number the visible rows 0.. and match visible_sessions.
#[test]
fn index_numbers_visible_sessions() {
    let mut config = Config::default();
    config.add_section("Alpha");
    config.add_section("Beta");
    config.assign("s2", "alpha");
    config.assign("s4", "beta");
    let snap = snapshot(&["s1", "s2", "s3", "s4"]);
    let collapsed = BTreeSet::from(["alpha".to_string()]);
    let rows = view::rows(&snap, &config, &collapsed);
    let indices: Vec<usize> = rows
        .iter()
        .filter_map(|row| match row {
            Row::Session { index, .. } => Some(*index),
            _ => None,
        })
        .collect();
    assert_eq!(indices, vec![0, 1, 2]);
    let from_rows: Vec<&str> = rows
        .iter()
        .filter_map(|row| match row {
            Row::Session { session, .. } => Some(session.session_id.as_str()),
            _ => None,
        })
        .collect();
    let visible: Vec<&str> = view::visible_sessions(&snap, &config, &collapsed)
        .iter()
        .map(|s| s.session_id.as_str())
        .collect();
    assert_eq!(visible, from_rows);
    assert_eq!(visible, vec!["s4", "s1", "s3"]);
}
