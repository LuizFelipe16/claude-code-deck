use eframe::egui;

use crate::data::jobs::JobState;
use crate::gui::{DeckApp, design};

mod row;
mod section;

/// A session as the board needs it, captured from the snapshot.
pub(super) struct RowData {
    /// The session's unique id, used for selection.
    pub id: String,
    /// Lifecycle state, driving the glyph and colour.
    pub state: JobState,
    /// Display title, ellipsised when it overflows the row.
    pub title: String,
    /// Whether the session is working/blocked but its process has died.
    pub stale: bool,
    /// Whether a live process backs the session (Attach vs Resume).
    pub is_alive: bool,
    /// Working directory, for the "Open in VS Code" context-menu action.
    pub cwd: Option<String>,
}

/// Renders the session board: custom-painted section headers and rows.
///
/// Each section in display order paints a clickable header that folds its
/// rows; unfolded sections list their member sessions, newest state first.
///
/// # Arguments
///
/// * `ui` - The egui ui for the left panel.
/// * `app` - The application state to read and mutate.
pub(super) fn render(ui: &mut egui::Ui, app: &mut DeckApp) {
    let scroll_to_selected = std::mem::take(&mut app.scroll_to_selected);
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if app.snapshot.sessions.is_empty() {
            ui.add_space(28.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("No sessions yet")
                        .size(design::SIZE_ROW)
                        .color(design::INK_MUTED),
                );
            });
            return;
        }
        let sections: Vec<(String, String)> = app
            .config
            .display_order()
            .iter()
            .map(|s| (s.id.clone(), s.name.clone()))
            .collect();
        for (id, name) in sections {
            let members = members_of(app, &id);
            let folded = app.config.folded.contains(&id);
            if section::header(ui, &name, members.len(), folded) {
                toggle_fold(app, &id);
            }
            if !folded {
                egui::Frame::default()
                    .inner_margin(egui::Margin::symmetric(4, 4))
                    .show(ui, |ui| {
                        for member in members {
                            let selected = app.selected.as_deref() == Some(member.id.as_str());
                            let resp =
                                row::session(ui, &member, selected, selected && scroll_to_selected);
                            if resp.clicked() {
                                app.select(&member.id);
                            }
                            let verb = if member.is_alive { "Attach" } else { "Resume" };
                            resp.context_menu(|ui| {
                                if ui.button(format!("\u{25b6} {verb} in App")).clicked() {
                                    app.select(&member.id);
                                    app.open_embed();
                                    ui.close();
                                }
                                if let Some(cwd) = member.cwd.clone()
                                    && ui.button("\u{2197} Open in VS Code").clicked()
                                {
                                    app.status = crate::gui::open::open_in_vscode(&cwd).err();
                                    ui.close();
                                }
                                if ui.button("\u{2715} Remove from board").clicked() {
                                    app.config.hide(&member.id);
                                    app.confirm_hide = false;
                                    app.save();
                                    app.refresh();
                                    ui.close();
                                }
                            });
                        }
                    });
            }
        }
    });
}

/// Collects the sessions assigned to a section, in snapshot order.
///
/// # Arguments
///
/// * `app` - The application state to read.
/// * `section_id` - The section whose members are gathered.
///
/// # Returns
///
/// The section's rows, ready to paint.
fn members_of(app: &DeckApp, section_id: &str) -> Vec<RowData> {
    app.snapshot
        .sessions
        .iter()
        .filter(|s| app.config.section_of(&s.session_id) == section_id)
        .map(|s| RowData {
            id: s.session_id.clone(),
            state: s.state,
            title: s.title.clone(),
            stale: is_stale(s.state, s.is_alive),
            is_alive: s.is_alive,
            cwd: s.cwd.clone(),
        })
        .collect()
}

/// Toggles a section's collapsed flag and persists it.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `section_id` - The section being folded or unfolded.
fn toggle_fold(app: &mut DeckApp, section_id: &str) {
    app.config.toggle_folded(section_id);
    app.save();
}

/// Reports whether a session is stale (was active but its process died).
///
/// # Arguments
///
/// * `state` - The session lifecycle state.
/// * `is_alive` - Whether a live process still backs the session.
///
/// # Returns
///
/// `true` when a working/blocked session has no live process.
fn is_stale(state: JobState, is_alive: bool) -> bool {
    matches!(state, JobState::Blocked | JobState::Working) && !is_alive
}
