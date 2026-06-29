use crate::app::AppState;
use crate::app::view::{self, Row};
use crate::data::snapshot::Session;

/// What the cursor points at, used to restore it after the rows rebuild.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Anchor {
    /// A section header, keyed by section id.
    Header(String),
    /// A session row, keyed by session id.
    Session(String),
}

impl Anchor {
    /// Reports whether this anchor refers to the given row.
    ///
    /// # Arguments
    ///
    /// * `row` - A candidate sidebar row.
    ///
    /// # Returns
    ///
    /// `true` when the row is the anchored header or session.
    fn matches(&self, row: &Row) -> bool {
        match (self, row) {
            (Anchor::Header(id), Row::Header { section_id, .. }) => section_id == id,
            (Anchor::Session(id), Row::Session { session, .. }) => &session.session_id == id,
            _ => false,
        }
    }
}

impl AppState {
    /// The navigable sidebar rows: section headers and visible sessions.
    ///
    /// # Returns
    ///
    /// The rows in display order; `selected` indexes this list.
    pub fn nav_rows(&self) -> Vec<Row<'_>> {
        view::rows(&self.snapshot, &self.config, &self.collapsed)
    }

    /// Lists the visible sessions, for callers that ignore headers.
    ///
    /// # Returns
    ///
    /// The sessions of all unfolded sections, in display order.
    pub fn visible_sessions(&self) -> Vec<&Session> {
        view::visible_sessions(&self.snapshot, &self.config, &self.collapsed)
    }

    /// Returns the session under the cursor, when the cursor is on one.
    ///
    /// # Returns
    ///
    /// The selected [`Session`], or `None` when the cursor is on a header
    /// or nothing is visible.
    pub fn selected_session(&self) -> Option<&Session> {
        match self.nav_rows().into_iter().nth(self.selected) {
            Some(Row::Session { session, .. }) => Some(session),
            _ => None,
        }
    }

    /// Reports whether the cursor is currently on a section header.
    ///
    /// # Returns
    ///
    /// `true` when the selected row is a header.
    pub(crate) fn on_header(&self) -> bool {
        matches!(
            self.nav_rows().into_iter().nth(self.selected),
            Some(Row::Header { .. })
        )
    }

    /// Resolves the section the cursor is in: a header's own id, or the
    /// section of the selected session.
    ///
    /// # Returns
    ///
    /// The section id, or `None` when nothing is selected.
    pub(crate) fn selected_section_id(&self) -> Option<String> {
        match self.nav_rows().into_iter().nth(self.selected)? {
            Row::Header { section_id, .. } => Some(section_id.to_string()),
            Row::Session { session, .. } => {
                Some(self.config.section_of(&session.session_id).to_string())
            }
        }
    }

    /// Captures what the cursor points at, for restoring after a rebuild.
    ///
    /// # Returns
    ///
    /// The anchor, or `None` when no row is selected.
    pub(crate) fn current_anchor(&self) -> Option<Anchor> {
        match self.nav_rows().into_iter().nth(self.selected)? {
            Row::Header { section_id, .. } => Some(Anchor::Header(section_id.to_string())),
            Row::Session { session, .. } => Some(Anchor::Session(session.session_id.clone())),
        }
    }

    /// Moves the cursor back onto the row matching `anchor`.
    ///
    /// When the anchored row is gone the cursor clamps to the nearest valid
    /// row, so the selection stays in range.
    ///
    /// # Arguments
    ///
    /// * `anchor` - The row the cursor should follow.
    pub(crate) fn restore_to(&mut self, anchor: Anchor) {
        let rows = self.nav_rows();
        let max = rows.len().saturating_sub(1);
        let found = rows.iter().position(|row| anchor.matches(row));
        self.selected = found.unwrap_or_else(|| self.selected.min(max));
    }

    /// Places the cursor on the first session row, else the first row.
    pub(crate) fn select_first_session(&mut self) {
        let rows = self.nav_rows();
        self.selected = rows
            .iter()
            .position(|row| matches!(row, Row::Session { .. }))
            .unwrap_or(0);
    }
}
