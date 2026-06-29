use std::collections::BTreeSet;

use crate::config::model::Config;
use crate::data::snapshot::Snapshot;

mod keys;
mod open;
mod prompt;
mod selection;
pub mod view;

pub(crate) use selection::Anchor;

#[cfg(test)]
mod tests;

/// Terminal-agnostic input events the app reacts to.
///
/// `main` maps crossterm key events onto this enum so the state machine
/// stays free of UI-framework types and trivially testable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// A printable character key.
    Char(char),
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Tab key.
    Tab,
    /// Enter key.
    Enter,
    /// Escape key.
    Esc,
    /// Backspace key.
    Backspace,
}

/// Which pane currently receives navigation input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// The sessions sidebar; j/k move the selection.
    Sidebar,
    /// The content pane; j/k scroll the text.
    Content,
}

/// Side effects the event loop must perform after an update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Exit the application.
    Quit,
    /// Persist the config to disk.
    SaveConfig,
    /// Resume the selected session in a new terminal.
    Resume,
    /// Copy the selected session id to the clipboard.
    CopyId,
    /// Open the selected session as an embedded terminal in the content pane.
    OpenEmbed,
}

/// Which surface the dashboard is currently showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The sessions board (sidebar + content).
    Board,
    /// An embedded `claude` terminal fills the content pane.
    Embedded,
}

/// What an open inline prompt is asking for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// Create a section named by the buffer.
    NewSection,
    /// Retitle the session in `target` with the buffer.
    RenameSession,
    /// Rename the section in `target` with the buffer.
    RenameSection,
    /// Confirm deleting the section in `target` with y/n.
    ConfirmDeleteSection,
}

/// An open inline prompt capturing keyboard input in the status bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// What the prompt is asking for.
    pub kind: PromptKind,
    /// Text typed so far.
    pub buffer: String,
    /// Session or section id being acted on; empty for `NewSection`.
    pub target: String,
}

/// The whole application state: data snapshot plus view state.
#[derive(Debug)]
pub struct AppState {
    /// Current merged view of all sessions.
    pub snapshot: Snapshot,
    /// Index of the selected session among the visible sessions.
    pub selected: usize,
    /// Pane that receives navigation input.
    pub focus: Focus,
    /// Scroll offset of the content pane, in lines.
    pub content_scroll: usize,
    /// Cached tail of the selected session's timeline, newest last.
    pub timeline: Vec<String>,
    /// Persisted user intent: sections, assignments, title overlays.
    pub config: Config,
    /// Ids of the sections currently folded in the sidebar.
    pub collapsed: BTreeSet<String>,
    /// The open inline prompt, when one is active.
    pub prompt: Option<Prompt>,
    /// One-line warning shown in the status bar, when present.
    pub notice: Option<String>,
    /// Whether the keybinding help overlay is currently shown.
    pub help_open: bool,
    /// Which surface is showing: the board or an embedded terminal.
    pub mode: Mode,
}

impl AppState {
    /// Creates an empty app state focused on the sidebar.
    ///
    /// # Returns
    ///
    /// The initial [`AppState`] with an empty snapshot and default config.
    pub fn new() -> Self {
        Self {
            snapshot: Snapshot::default(),
            selected: 0,
            focus: Focus::Sidebar,
            content_scroll: 0,
            timeline: Vec::new(),
            config: Config::default(),
            collapsed: BTreeSet::new(),
            prompt: None,
            notice: None,
            help_open: false,
            mode: Mode::Board,
        }
    }

    /// Applies one input event and returns the actions to perform.
    ///
    /// While a prompt is open every input feeds it (so `q` types a letter
    /// instead of quitting); otherwise the input drives navigation and the
    /// section commands.
    ///
    /// # Arguments
    ///
    /// * `input` - The input event to apply.
    ///
    /// # Returns
    ///
    /// Side effects for the event loop; empty for pure state changes.
    pub fn update(&mut self, input: Input) -> Vec<Action> {
        if self.prompt.is_some() {
            prompt::handle(self, input)
        } else {
            keys::handle(self, input)
        }
    }

    /// Replaces the snapshot, keeping the cursor on the same row.
    ///
    /// Title overlays from the config are applied first; the cursor then
    /// follows its previous row (section header or session) to its new
    /// position, clamping when that row is gone. A fresh snapshot starts the
    /// cursor on the first session.
    ///
    /// # Arguments
    ///
    /// * `snapshot` - The freshly scanned snapshot.
    pub fn set_snapshot(&mut self, snapshot: Snapshot) {
        let was_empty = self.snapshot.sessions.is_empty();
        let anchor = self.current_anchor();
        self.snapshot = snapshot;
        for session in &mut self.snapshot.sessions {
            if let Some(title) = self.config.titles.get(&session.session_id) {
                session.title = title.clone();
            }
        }
        match anchor {
            Some(anchor) if !was_empty => self.restore_to(anchor),
            _ => self.select_first_session(),
        }
    }
}

impl Default for AppState {
    /// Equivalent to [`AppState::new`].
    fn default() -> Self {
        Self::new()
    }
}
