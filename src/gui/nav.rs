use std::collections::BTreeSet;

use crate::config::model::Config;

/// A direction to move the board selection.
pub(super) enum Dir {
    /// Toward the top of the list.
    Up,
    /// Toward the bottom of the list.
    Down,
}

/// Lists the visible session ids in board order, skipping folded sections.
///
/// Mirrors the sidebar: sections in display order (user sections first, Inbox
/// last); within each unfolded section, the sessions assigned to it in
/// snapshot order. Sessions in a folded section are omitted, so the result is
/// exactly what is on screen and therefore navigable.
///
/// # Arguments
///
/// * `config` - The section layout and session assignments.
/// * `session_ids` - All session ids in snapshot order.
/// * `folded` - Ids of the sections currently folded shut.
///
/// # Returns
///
/// The navigable session ids, top to bottom.
pub(super) fn visible_order(
    config: &Config,
    session_ids: &[String],
    folded: &BTreeSet<String>,
) -> Vec<String> {
    let mut order = Vec::new();
    for section in config.display_order() {
        if folded.contains(&section.id) {
            continue;
        }
        for id in session_ids {
            if config.section_of(id) == section.id {
                order.push(id.clone());
            }
        }
    }
    order
}

/// Computes the selection after one step in `dir`, clamped at the ends.
///
/// With no current selection the first row is chosen; moving past either end
/// stays on the end row.
///
/// # Arguments
///
/// * `order` - The visible session ids, top to bottom.
/// * `selected` - The currently selected id, if any.
/// * `dir` - The direction to move.
///
/// # Returns
///
/// The id to select next, or `None` when there is nothing to select.
pub(super) fn step(order: &[String], selected: Option<&str>, dir: Dir) -> Option<String> {
    if order.is_empty() {
        return None;
    }
    let current = selected.and_then(|id| order.iter().position(|x| x == id));
    let next = match (current, dir) {
        (None, _) => 0,
        (Some(i), Dir::Up) => i.saturating_sub(1),
        (Some(i), Dir::Down) => (i + 1).min(order.len() - 1),
    };
    Some(order[next].clone())
}
