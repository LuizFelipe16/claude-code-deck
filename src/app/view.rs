use std::collections::BTreeSet;

use crate::config::model::Config;
use crate::data::snapshot::{Session, Snapshot};

/// One sidebar row: a section header or a visible session.
#[derive(Debug)]
pub enum Row<'a> {
    /// A section header with its fold state and member count.
    Header {
        /// Stable id of the section.
        section_id: &'a str,
        /// Display name of the section.
        name: &'a str,
        /// Number of sessions belonging to the section.
        count: usize,
        /// Whether the section is currently folded.
        collapsed: bool,
    },
    /// A visible session row.
    Session {
        /// The session shown on this row.
        session: &'a Session,
        /// Position of this row among all visible session rows.
        index: usize,
    },
}

/// Builds the sidebar rows: sections in config order with their sessions.
///
/// Every section emits a header counting its members; sessions keep the
/// snapshot order within their section (the snapshot is pre-sorted
/// blocked-first, so blocked sessions bubble up automatically). Collapsed
/// sections emit only their header. `index` numbers the visible session
/// rows 0.. in row order — it is what `AppState::selected` refers to.
///
/// # Arguments
///
/// * `snapshot` - The current session snapshot.
/// * `config` - Sections and assignments.
/// * `collapsed` - Ids of the folded sections.
///
/// # Returns
///
/// The rows in display order.
pub fn rows<'a>(
    snapshot: &'a Snapshot,
    config: &'a Config,
    collapsed: &BTreeSet<String>,
) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    let mut index = 0;
    for section in config.display_order() {
        let members: Vec<&Session> = snapshot
            .sessions
            .iter()
            .filter(|s| config.section_of(&s.session_id) == section.id)
            .collect();
        let folded = collapsed.contains(&section.id);
        rows.push(Row::Header {
            section_id: &section.id,
            name: &section.name,
            count: members.len(),
            collapsed: folded,
        });
        if folded {
            continue;
        }
        for session in members {
            rows.push(Row::Session { session, index });
            index += 1;
        }
    }
    rows
}

/// Lists the visible sessions in the same order as their [`rows`] indices.
///
/// # Arguments
///
/// * `snapshot` - The current session snapshot.
/// * `config` - Sections and assignments.
/// * `collapsed` - Ids of the folded sections.
///
/// # Returns
///
/// The visible sessions; position k is the session with row index k.
pub fn visible_sessions<'a>(
    snapshot: &'a Snapshot,
    config: &'a Config,
    collapsed: &BTreeSet<String>,
) -> Vec<&'a Session> {
    rows(snapshot, config, collapsed)
        .into_iter()
        .filter_map(|row| match row {
            Row::Session { session, .. } => Some(session),
            Row::Header { .. } => None,
        })
        .collect()
}
