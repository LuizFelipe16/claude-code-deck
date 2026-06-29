use eframe::egui;

use crate::embed::launch::agent_view_args;
use crate::gui::{DeckApp, embedding, pending, widgets};

/// Draws the top-bar "+ New session" button.
///
/// Clicking opens the native folder picker; once a folder is chosen, the
/// background-agent view (`claude agents`) is opened in the embedded terminal
/// in that folder, and a pending marker is recorded so the agent the user
/// dispatches there is auto-selected on the board once it appears as a job.
///
/// # Arguments
///
/// * `ui` - The egui ui to draw into.
/// * `app` - The application state to mutate.
pub(super) fn button(ui: &mut egui::Ui, app: &mut DeckApp) {
    if widgets::button(ui, "\u{002b} New session", widgets::Kind::Primary).clicked()
        && let Some(path) = rfd::FileDialog::new().pick_folder()
    {
        let dir = path.to_string_lossy().into_owned();
        let existing = app.snapshot.sessions.iter().map(|s| s.session_id.clone());
        let marker = pending::awaiting(existing, &dir);
        app.pending_new = Some(marker);
        let key = format!("new:{dir}");
        embedding::open(app, key, agent_view_args(), dir);
    }
}
