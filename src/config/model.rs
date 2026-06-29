use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub use crate::config::notify::NotifyPrefs;
use crate::config::slug::slugify;

/// A user-created section that groups sessions in the sidebar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    /// Stable kebab-case identifier, never shown to the user.
    #[serde(default)]
    pub id: String,
    /// Display name, freely renameable without changing the id.
    #[serde(default)]
    pub name: String,
}

/// All user intent persisted by claude-deck.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    /// Sections in display order.
    #[serde(default)]
    pub sections: Vec<Section>,
    /// Maps session_id to the section_id it was assigned to.
    #[serde(default)]
    pub assignments: BTreeMap<String, String>,
    /// Maps session_id to its overlay title.
    #[serde(default)]
    pub titles: BTreeMap<String, String>,
    /// Notification preferences.
    #[serde(default)]
    pub notify: NotifyPrefs,
    /// Session ids hidden from the board (claude-deck-only, never deleted).
    #[serde(default)]
    pub hidden: BTreeSet<String>,
    /// Section ids the user has collapsed on the board.
    #[serde(default)]
    pub folded: BTreeSet<String>,
}

impl Default for Config {
    /// Returns a config with the single built-in Inbox section and no overrides.
    fn default() -> Self {
        Config {
            sections: vec![Section {
                id: Config::INBOX_ID.to_string(),
                name: "Inbox".to_string(),
            }],
            assignments: BTreeMap::new(),
            titles: BTreeMap::new(),
            notify: NotifyPrefs::default(),
            hidden: BTreeSet::new(),
            folded: BTreeSet::new(),
        }
    }
}

impl Config {
    /// Id of the built-in Inbox section, the implicit home of every session.
    pub const INBOX_ID: &str = "inbox";

    /// Adds a section named `name` and returns its generated stable id.
    ///
    /// The id is a kebab-case slug of the name; on collision a `-2`, `-3`, …
    /// suffix is appended. A blank name is rejected: nothing is added and the
    /// inbox id is returned.
    ///
    /// # Arguments
    ///
    /// * `name` - Display name for the new section.
    ///
    /// # Returns
    ///
    /// The id of the new section, or `"inbox"` when the name was blank.
    pub fn add_section(&mut self, name: &str) -> String {
        let base = slugify(name);
        if base.is_empty() {
            return Self::INBOX_ID.to_string();
        }
        let mut id = base.clone();
        let mut suffix = 2;
        while self.sections.iter().any(|s| s.id == id) {
            id = format!("{base}-{suffix}");
            suffix += 1;
        }
        self.sections.push(Section {
            id: id.clone(),
            name: name.trim().to_string(),
        });
        id
    }

    /// Renames the section with id `id`, keeping the id unchanged.
    ///
    /// # Arguments
    ///
    /// * `id` - Id of the section to rename.
    /// * `name` - New display name.
    ///
    /// # Returns
    ///
    /// `true` on success, `false` when the id is unknown or the name blank.
    pub fn rename_section(&mut self, id: &str, name: &str) -> bool {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return false;
        }
        match self.sections.iter_mut().find(|s| s.id == id) {
            Some(section) => {
                section.name = trimmed.to_string();
                true
            }
            None => false,
        }
    }

    /// Deletes the section with id `id` and drops its session assignments.
    ///
    /// Affected sessions fall back to Inbox implicitly; Inbox itself cannot be deleted.
    ///
    /// # Arguments
    ///
    /// * `id` - Id of the section to delete.
    ///
    /// # Returns
    ///
    /// `true` on success, `false` for `"inbox"` or an unknown id.
    pub fn delete_section(&mut self, id: &str) -> bool {
        if id == Self::INBOX_ID {
            return false;
        }
        let before = self.sections.len();
        self.sections.retain(|s| s.id != id);
        if self.sections.len() == before {
            return false;
        }
        self.assignments.retain(|_, section_id| section_id != id);
        true
    }

    /// Resolves the section a session belongs to.
    ///
    /// # Arguments
    ///
    /// * `session_id` - Session to look up.
    ///
    /// # Returns
    ///
    /// The assigned section id when that section still exists, else `"inbox"`.
    pub fn section_of(&self, session_id: &str) -> &str {
        match self.assignments.get(session_id) {
            Some(id) if self.sections.iter().any(|s| s.id == *id) => id,
            _ => Self::INBOX_ID,
        }
    }

    /// Returns the sections in display order: user sections first, Inbox last.
    ///
    /// Inbox typically holds every unsorted session, so keeping it last lets a
    /// freshly created (empty) section appear at the top where it is visible
    /// rather than buried beneath the Inbox list.
    ///
    /// # Returns
    ///
    /// References to the sections, Inbox moved to the end.
    pub fn display_order(&self) -> Vec<&Section> {
        let mut ordered: Vec<&Section> = self
            .sections
            .iter()
            .filter(|s| s.id != Self::INBOX_ID)
            .collect();
        ordered.extend(self.sections.iter().filter(|s| s.id == Self::INBOX_ID));
        ordered
    }

    /// Assigns a session to a section.
    ///
    /// Assigning to `"inbox"` removes the entry instead, since Inbox is the
    /// implicit default.
    ///
    /// # Arguments
    ///
    /// * `session_id` - Session to assign.
    /// * `section_id` - Target section id.
    pub fn assign(&mut self, session_id: &str, section_id: &str) {
        if section_id == Self::INBOX_ID {
            self.assignments.remove(session_id);
        } else {
            self.assignments
                .insert(session_id.to_string(), section_id.to_string());
        }
    }

    /// Hides a session from the board.
    ///
    /// This is a claude-deck-only overlay: the session's `~/.claude` data is
    /// never touched, so the hide is reversible by clearing the entry.
    ///
    /// # Arguments
    ///
    /// * `session_id` - Session to hide.
    pub fn hide(&mut self, session_id: &str) {
        self.hidden.insert(session_id.to_string());
    }

    /// Toggles whether a section is collapsed on the board.
    ///
    /// # Arguments
    ///
    /// * `section_id` - The section to fold or unfold.
    pub fn toggle_folded(&mut self, section_id: &str) {
        if !self.folded.remove(section_id) {
            self.folded.insert(section_id.to_string());
        }
    }

    /// Sets the overlay title of a session; a blank title removes the overlay.
    ///
    /// # Arguments
    ///
    /// * `session_id` - Session to retitle.
    /// * `title` - New overlay title, or blank to clear.
    pub fn set_title(&mut self, session_id: &str, title: &str) {
        if title.trim().is_empty() {
            self.titles.remove(session_id);
        } else {
            self.titles
                .insert(session_id.to_string(), title.to_string());
        }
    }

    /// Drops assignments and titles for sessions no longer known.
    ///
    /// # Arguments
    ///
    /// * `known` - The set of session ids that still exist.
    ///
    /// # Returns
    ///
    /// `true` when at least one entry was removed.
    pub fn gc(&mut self, known: &BTreeSet<String>) -> bool {
        let before = self.assignments.len() + self.titles.len();
        self.assignments
            .retain(|session_id, _| known.contains(session_id));
        self.titles
            .retain(|session_id, _| known.contains(session_id));
        before != self.assignments.len() + self.titles.len()
    }
}
