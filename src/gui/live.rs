use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use eframe::egui;

use crate::alert::transitions::{Transition, TransitionKind};
use crate::gui::native_notify;
use crate::home_dir;
use crate::watch::watcher::{self, WatchHandle};

/// Starts watching `~/.claude` and waking the window on every change.
///
/// A bridge thread sets the shared `dirty` flag and requests an egui repaint
/// whenever the debounced watcher fires, so the UI updates without polling.
///
/// # Arguments
///
/// * `ctx` - The egui context to repaint on change.
/// * `dirty` - Flag set true when a rescan is needed.
///
/// # Returns
///
/// The watcher handle to keep alive, or `None` when watching failed (the
/// window then relies on the manual Refresh button).
pub(super) fn spawn_watch(ctx: egui::Context, dirty: Arc<AtomicBool>) -> Option<WatchHandle> {
    let home = home_dir();
    let dirs = vec![home.join(".claude/jobs"), home.join(".claude/sessions")];
    let (tx, rx) = mpsc::channel();
    let handle = watcher::spawn(&dirs, tx).ok()?;
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            dirty.store(true, Ordering::SeqCst);
            ctx.request_repaint();
        }
    });
    Some(handle)
}

/// Fires a native notification per transition, each on its own thread.
///
/// Channel senders shell out (osascript / terminal-notifier) and can take
/// ~100ms, so they never run on the UI thread.
///
/// # Arguments
///
/// * `transitions` - Transitions detected by the latest rescan.
/// * `icon` - Optional side-thumbnail image path for the notification.
pub(super) fn notify(transitions: Vec<Transition>, icon: Option<String>) {
    for transition in transitions {
        let body = transition.body.chars().take(120).collect::<String>();
        native_notify::send(
            &transition.title,
            label(transition.kind),
            &body,
            icon.as_deref(),
        );
    }
}

/// Returns the human label for a transition kind.
///
/// # Arguments
///
/// * `kind` - The transition kind.
///
/// # Returns
///
/// A short label like "needs input".
fn label(kind: TransitionKind) -> &'static str {
    match kind {
        TransitionKind::Blocked => "needs input",
        TransitionKind::Done => "completed",
        TransitionKind::Failed => "failed",
    }
}
