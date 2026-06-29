use std::collections::BTreeSet;
use std::sync::mpsc;
use std::time::Duration;

use crossterm::event::KeyEvent;

use crate::alert::channel;
use crate::app::{Action, AppState, Mode};
use crate::config::store::Store;
use crate::embed::pty::EmbeddedSession;
use crate::home_dir;
use crate::ui;
use crate::watch::{poll, watcher};

mod actions;
mod embed;
mod input;
mod notify;
mod refresh;

const HEARTBEAT: Duration = Duration::from_secs(30);
const EMBED_TICK: Duration = Duration::from_millis(30);
const POLL_INTERVAL: Duration = Duration::from_secs(1);
const TIMELINE_LINES: usize = 12;

/// Events the main loop reacts to.
#[derive(Debug, Clone, Copy)]
pub enum Event {
    /// A raw key press, routed to the board or the embedded terminal.
    Key(KeyEvent),
    /// The watched `~/.claude` directories changed; rescan.
    Dirty,
}

/// Runs the interactive dashboard until the user quits.
///
/// Wires keyboard input, file watching (FSEvents, or mtime polling with
/// `--poll`/as fallback), snapshot diffing and macOS notifications into one
/// event loop. `ratatui::init` installs a panic hook restoring the terminal.
///
/// # Arguments
///
/// * `poll_mode` - Force mtime polling instead of FSEvents.
pub fn run_tui(poll_mode: bool) {
    let mut terminal = ratatui::init();
    let (tx, rx) = mpsc::channel();
    input::spawn(tx.clone());
    let _guards = spawn_watch(tx, poll_mode);
    let channel = channel::detect();
    let store = Store::new(Store::default_path());
    let mut app = AppState::new();
    let (config, warning) = store.load();
    app.config = config;
    app.notice = warning;
    let mut embed: Option<EmbeddedSession> = None;
    refresh::refresh_and_notify(&mut app, channel);
    gc_config(&mut app, &store);
    notify::self_test(&mut app, &store, channel);
    loop {
        let _ = terminal.draw(|frame| ui::draw(frame, &app, embed.as_mut()));
        let timeout = if app.mode == Mode::Embedded {
            EMBED_TICK
        } else {
            HEARTBEAT
        };
        match rx.recv_timeout(timeout) {
            Ok(Event::Key(key)) => {
                if handle_key(&mut app, &store, &mut embed, key) {
                    break;
                }
            }
            Ok(Event::Dirty) | Err(mpsc::RecvTimeoutError::Timeout) => {
                if app.mode != Mode::Embedded {
                    refresh::refresh_and_notify(&mut app, channel);
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    ratatui::restore();
}

/// Routes a key press to the embedded terminal or the board.
///
/// In embedded mode keys forward to the pty (the exit chord closes it); on
/// the board they map to board inputs and run the normal action handler.
///
/// # Arguments
///
/// * `app` - Application state.
/// * `store` - Config persistence.
/// * `embed` - The embedded session slot, when one is open.
/// * `key` - The raw key event.
///
/// # Returns
///
/// `true` when the app should quit.
fn handle_key(
    app: &mut AppState,
    store: &Store,
    embed: &mut Option<EmbeddedSession>,
    key: KeyEvent,
) -> bool {
    if app.mode == Mode::Embedded {
        if let Some(session) = embed
            && embed::handle_key(session, app, key)
        {
            *embed = None;
        }
        return false;
    }
    let Some(input) = input::map_board_key(key) else {
        return false;
    };
    handle_input(app, store, embed, input)
}

/// Applies one board input to the app and performs its actions.
///
/// Any key press clears the status-bar notice. Resume, copy and open-embed
/// read the selected session straight from the app, so actions stay
/// payload-free.
///
/// # Arguments
///
/// * `app` - Application state.
/// * `store` - Config persistence.
/// * `embed` - The embedded session slot, filled when opening one.
/// * `input` - The board input.
///
/// # Returns
///
/// `true` when the app should quit.
fn handle_input(
    app: &mut AppState,
    store: &Store,
    embed: &mut Option<EmbeddedSession>,
    input: crate::app::Input,
) -> bool {
    app.notice = None;
    let before = selected_id(app);
    let actions = app.update(input);
    if actions.contains(&Action::Quit) {
        return true;
    }
    if actions.contains(&Action::SaveConfig) {
        save_config(app, store);
    }
    if actions.contains(&Action::Resume) {
        actions::resume_selected(app);
    }
    if actions.contains(&Action::CopyId) {
        actions::copy_selected_id(app);
    }
    if actions.contains(&Action::OpenEmbed) {
        *embed = embed::open(app);
    }
    if selected_id(app) != before {
        refresh::refresh_timeline(app);
    }
    false
}

/// Starts file watching, falling back to polling when FSEvents fails.
///
/// A bridge thread converts watch pings into [`Event::Dirty`].
///
/// # Arguments
///
/// * `tx` - Channel into the main event loop.
/// * `poll_mode` - Force mtime polling instead of FSEvents.
///
/// # Returns
///
/// Guards keeping the watcher or poller alive for the app's lifetime.
fn spawn_watch(
    tx: mpsc::Sender<Event>,
    poll_mode: bool,
) -> (Option<watcher::WatchHandle>, Option<poll::PollHandle>) {
    let home = home_dir();
    let dirs = vec![home.join(".claude/jobs"), home.join(".claude/sessions")];
    let (dirty_tx, dirty_rx) = mpsc::channel();
    std::thread::spawn(move || {
        while dirty_rx.recv().is_ok() {
            if tx.send(Event::Dirty).is_err() {
                return;
            }
        }
    });
    let watch_guard = if poll_mode {
        None
    } else {
        watcher::spawn(&dirs, dirty_tx.clone()).ok()
    };
    let poll_guard = watch_guard
        .is_none()
        .then(|| poll::spawn(dirs, POLL_INTERVAL, dirty_tx));
    (watch_guard, poll_guard)
}

/// Returns the id of the selected session, when one is visible.
///
/// # Arguments
///
/// * `app` - Application state to inspect.
///
/// # Returns
///
/// The selected session id, or `None` without a visible selection.
fn selected_id(app: &AppState) -> Option<String> {
    app.selected_session().map(|s| s.session_id.clone())
}

/// Drops config entries for vanished sessions and persists when changed.
///
/// # Arguments
///
/// * `app` - Application state holding snapshot and config.
/// * `store` - Config persistence.
fn gc_config(app: &mut AppState, store: &Store) {
    let known: BTreeSet<String> = app
        .snapshot
        .sessions
        .iter()
        .map(|s| s.session_id.clone())
        .collect();
    if app.config.gc(&known) {
        save_config(app, store);
    }
}

/// Saves the config, surfacing a failure as a status bar notice.
///
/// # Arguments
///
/// * `app` - Application state holding the config and notice.
/// * `store` - Config persistence.
fn save_config(app: &mut AppState, store: &Store) {
    if let Err(err) = store.save(&app.config) {
        app.notice = Some(format!("config save failed: {err}"));
    }
}
