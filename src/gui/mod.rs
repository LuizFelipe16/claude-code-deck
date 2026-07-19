use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use eframe::egui;

use crate::alert::transitions;
use crate::config::model::Config;
use crate::config::store::Store;
use crate::data::snapshot::{Session, Snapshot};
use crate::data::timeline;
use crate::embed::pty::EmbeddedSession;
use crate::home_dir;
use crate::watch::watcher::WatchHandle;

mod create;
mod design;
mod detail;
mod embedding;
mod frame;
mod live;
mod native_notify;
mod nav;
mod open;
mod panes;
mod pending;
mod record;
mod sidebar;
mod status;
mod support;
mod terminal;
#[cfg(test)]
mod tests;
mod theme;
mod voice;
mod widgets;
mod window;

pub use window::run;

const TIMELINE_LINES: usize = 12;

/// Maximum number of terminal panes shown side by side.
const MAX_PANES: usize = 4;

/// The desktop application state.
pub(crate) struct DeckApp {
    /// Most recent scan of all sessions.
    snapshot: Snapshot,
    /// Persisted user intent: sections, assignments, title overlays.
    config: Config,
    /// Persistence backing `config`.
    store: Store,
    /// Session id of the selected row, if any.
    selected: Option<String>,
    /// Cached timeline tail for the selected session, oldest first.
    timeline: Vec<String>,
    /// Buffer for the new-section text field.
    new_section: String,
    /// Buffer for renaming the selected session.
    rename_buf: String,
    /// Transient status line (e.g. a save failure).
    status: Option<String>,
    /// Set true by the watcher thread when a rescan is needed.
    dirty: Arc<AtomicBool>,
    /// Keeps the file watcher alive for the app's lifetime.
    _watch: Option<WatchHandle>,
    /// The egui context, kept to wake the UI from background pty readers.
    ctx: egui::Context,
    /// All live embedded `claude` sessions, keyed by id or `new:<dir>`.
    sessions: std::collections::HashMap<String, EmbeddedSession>,
    /// Keys of the visible panes, left to right (at most `MAX_PANES`).
    panes: Vec<String>,
    /// Key of the pane holding keyboard focus, if any.
    focused_pane: Option<String>,
    /// Set true when an embed opens, to grab keyboard focus next frame.
    focus_terminal: bool,
    /// Scrollback view offset per session key, in lines (0 = live).
    term_scroll: std::collections::HashMap<String, usize>,
    /// Path to the on-disk app icon used in notifications, when available.
    notify_icon: Option<String>,
    /// Set by the top-bar Close button to exit the embedded terminal.
    request_close_embed: bool,
    /// Set when keyboard navigation moves the selection, to scroll it in view.
    scroll_to_selected: bool,
    /// A just-created session awaited in the scan, to auto-select on arrival.
    pending_new: Option<pending::Pending>,
    /// Whether the selected session's "remove from board" is armed to confirm.
    confirm_hide: bool,
    /// The in-progress (or transcribing) voice recording, started by the record button.
    voice: Option<voice::Recording>,
    /// Characters of live transcript already typed into `voice`'s pane, so the next
    /// update knows how much to erase before pasting the revised hypothesis.
    voice_sent_chars: usize,
}

impl DeckApp {
    /// Builds the app: loads config, starts watching, scans `~/.claude`.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The egui context, used to wake the window on file changes.
    ///
    /// # Returns
    ///
    /// The initialized app.
    fn new(ctx: egui::Context) -> Self {
        theme::apply(&ctx);
        native_notify::init();
        voice::init();
        let notify_icon = support::install_icon();
        let store = Store::new(Store::default_path());
        let (config, warning) = store.load();
        let dirty = Arc::new(AtomicBool::new(false));
        let watch = live::spawn_watch(ctx.clone(), dirty.clone());
        let mut app = Self {
            snapshot: Snapshot::default(),
            config,
            store,
            selected: None,
            timeline: Vec::new(),
            new_section: String::new(),
            rename_buf: String::new(),
            status: warning,
            dirty,
            _watch: watch,
            ctx,
            sessions: std::collections::HashMap::new(),
            panes: Vec::new(),
            focused_pane: None,
            focus_terminal: false,
            term_scroll: std::collections::HashMap::new(),
            notify_icon,
            request_close_embed: false,
            scroll_to_selected: false,
            pending_new: None,
            confirm_hide: false,
            voice: None,
            voice_sent_chars: 0,
        };
        app.refresh();
        app
    }

    /// Opens the selected session as an embedded terminal in the app.
    ///
    /// A live background agent is attached; an ended session is resumed.
    pub(crate) fn open_embed(&mut self) {
        let Some(session) = self.selected_session() else {
            return;
        };
        let id = session.session_id.clone();
        let cwd = session.cwd.clone().unwrap_or_default();
        let args = crate::embed::launch::embed_args(
            session.is_alive,
            session.job_short.as_deref(),
            &session.session_id,
        );
        embedding::open(self, id, args, cwd);
    }

    /// Rescans `~/.claude`, notifies on transitions, keeps the selection.
    ///
    /// Title overlays are applied first; transitions are diffed against the
    /// previous snapshot, so the first scan (against an empty snapshot) is
    /// silent.
    fn refresh(&mut self) {
        let prev = std::mem::take(&mut self.snapshot);
        self.snapshot = support::scan();
        for session in &mut self.snapshot.sessions {
            if let Some(title) = self.config.titles.get(&session.session_id) {
                session.title = title.clone();
            }
        }
        self.snapshot
            .sessions
            .retain(|s| !self.config.hidden.contains(&s.session_id));
        let changes = transitions::diff(&prev, &self.snapshot, &self.config.notify);
        live::notify(changes, self.notify_icon.clone());
        let present = self
            .selected
            .as_ref()
            .is_some_and(|id| self.snapshot.sessions.iter().any(|s| &s.session_id == id));
        if !present {
            let first = self.snapshot.sessions.first().map(|s| s.session_id.clone());
            self.selected = first;
        }
        self.sync_rename_buf();
        self.reload_timeline();
        pending::resolve(self);
    }

    /// Selects a session by id and refreshes per-selection caches.
    ///
    /// # Arguments
    ///
    /// * `session_id` - The session to select.
    pub(crate) fn select(&mut self, session_id: &str) {
        self.selected = Some(session_id.to_string());
        self.confirm_hide = false;
        self.sync_rename_buf();
        self.reload_timeline();
    }

    /// Returns the selected session, if one is still present.
    ///
    /// # Returns
    ///
    /// The selected [`Session`], or `None`.
    pub(crate) fn selected_session(&self) -> Option<&Session> {
        let id = self.selected.as_ref()?;
        self.snapshot.sessions.iter().find(|s| &s.session_id == id)
    }

    /// Persists the config, surfacing a failure in the status line.
    pub(crate) fn save(&mut self) {
        if let Err(err) = self.store.save(&self.config) {
            self.status = Some(format!("save failed: {err}"));
        }
    }

    /// Resets the rename buffer to the selected session's current title.
    fn sync_rename_buf(&mut self) {
        self.rename_buf = self
            .selected_session()
            .map(|s| s.title.clone())
            .unwrap_or_default();
    }

    /// Rebuilds the cached timeline tail for the selected session.
    fn reload_timeline(&mut self) {
        self.timeline = self
            .selected_session()
            .and_then(|s| s.job_short.clone())
            .map(|short| {
                let path = home_dir()
                    .join(".claude/jobs")
                    .join(short)
                    .join("timeline.jsonl");
                timeline::tail(&path, TIMELINE_LINES)
            })
            .unwrap_or_default();
    }
}
