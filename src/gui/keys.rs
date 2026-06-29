use eframe::egui;

use crate::gui::{DeckApp, nav};

/// Drives the session board from the keyboard when no pane owns the keyboard.
///
/// Arrow Up/Down move the selection through the visible board order; Right
/// arrow opens the selected session in a terminal pane (→ goes right into the
/// session, ← comes back). Input is ignored whenever a terminal pane or text
/// field owns the keyboard, so typing in a session, the section field, or the
/// rename field is unaffected — but with a pane open yet unfocused, → can open
/// a second session alongside it.
///
/// # Arguments
///
/// * `app` - The application state to read and mutate.
/// * `ctx` - The egui context for this frame's input.
pub(super) fn handle_board(app: &mut DeckApp, ctx: &egui::Context) {
    if ctx.wants_keyboard_input() {
        return;
    }
    let (up, down, open) = ctx.input(|i| {
        (
            i.key_pressed(egui::Key::ArrowUp),
            i.key_pressed(egui::Key::ArrowDown),
            i.key_pressed(egui::Key::ArrowRight),
        )
    });
    if up || down {
        let session_ids: Vec<String> = app
            .snapshot
            .sessions
            .iter()
            .map(|s| s.session_id.clone())
            .collect();
        let order = nav::visible_order(&app.config, &session_ids, &app.config.folded);
        let dir = if up { nav::Dir::Up } else { nav::Dir::Down };
        if let Some(id) = nav::step(&order, app.selected.as_deref(), dir) {
            app.select(&id);
            app.scroll_to_selected = true;
        }
    }
    if open && app.selected_session().is_some() {
        app.open_embed();
    }
}
