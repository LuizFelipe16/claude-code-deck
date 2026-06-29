use eframe::egui::{self, Margin, RichText};

use crate::gui::detail::{self, hairline, label};
use crate::gui::{DeckApp, design, widgets};

/// Renders the title editor and the section mover, between hairlines.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `app` - The application state to read and mutate.
pub(super) fn editors(ui: &mut egui::Ui, app: &mut DeckApp) {
    hairline(ui);
    let session_id = app.selected_session().unwrap().session_id.clone();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        label(ui, "Title");
        let edit = egui::TextEdit::singleline(&mut app.rename_buf)
            .desired_width(220.0)
            .background_color(design::BELOW_CANVAS)
            .margin(Margin::symmetric(10, 6));
        ui.add(edit);
        if widgets::button(ui, "Rename", widgets::Kind::Secondary).clicked() {
            commit_rename(app, &session_id);
        }
        ui.add_space(8.0);
        label(ui, "Section");
        section_combo(ui, app, &session_id);
    });
}

/// Commits the rename buffer to config and the live snapshot.
///
/// # Arguments
///
/// * `app` - The application state to mutate.
/// * `session_id` - The session being renamed.
fn commit_rename(app: &mut DeckApp, session_id: &str) {
    let title = app.rename_buf.clone();
    app.config.set_title(session_id, &title);
    if let Some(s) = app
        .snapshot
        .sessions
        .iter_mut()
        .find(|s| s.session_id == session_id)
    {
        s.title = title;
    }
    app.save();
}

/// Renders the section dropdown that moves the session between sections.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `app` - The application state to read and mutate.
/// * `session_id` - The selected session id.
fn section_combo(ui: &mut egui::Ui, app: &mut DeckApp, session_id: &str) {
    let current = app.config.section_of(session_id).to_string();
    let current_name = section_name(app, &current);
    let sections: Vec<(String, String)> = app
        .config
        .display_order()
        .iter()
        .map(|s| (s.id.clone(), s.name.clone()))
        .collect();
    egui::ComboBox::from_id_salt("move-section")
        .selected_text(current_name)
        .show_ui(ui, |ui| {
            for (id, name) in sections {
                if ui.selectable_label(id == current, name).clicked() && id != current {
                    app.config.assign(session_id, &id);
                    app.save();
                }
            }
        });
}

/// Looks up a section's display name by id.
///
/// # Arguments
///
/// * `app` - The application state.
/// * `section_id` - The section id to resolve.
///
/// # Returns
///
/// The display name, or the id when not found.
fn section_name(app: &DeckApp, section_id: &str) -> String {
    app.config
        .sections
        .iter()
        .find(|s| s.id == section_id)
        .map(|s| s.name.clone())
        .unwrap_or_else(|| section_id.to_string())
}

/// Renders the stacked read-only fields, between hairlines.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `app` - The application state to read.
pub(super) fn read_only(ui: &mut egui::Ui, app: &DeckApp) {
    hairline(ui);
    let session = app.selected_session().unwrap();
    field(ui, "Detail", session.detail.as_deref(), design::VALUE);
    field(ui, "Intent", session.intent.as_deref(), design::VALUE);
    cwd_branch(ui, session.cwd.as_deref(), session.branch.as_deref());
    field(ui, "Result", session.result.as_deref(), design::VALUE);
}

/// Renders one labelled field stacked vertically, skipping `None`.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `name` - The field label.
/// * `value` - The field value, skipped when `None`.
/// * `color` - The value colour.
fn field(ui: &mut egui::Ui, name: &str, value: Option<&str>, color: egui::Color32) {
    let Some(value) = value else {
        return;
    };
    label(ui, name);
    ui.add_space(6.0);
    ui.label(RichText::new(value).size(12.0).color(color));
    ui.add_space(16.0);
}

/// Renders the cwd and branch fields side by side, skipping absent ones.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `cwd` - The working directory value.
/// * `branch` - The worktree branch value, painted in cyan.
fn cwd_branch(ui: &mut egui::Ui, cwd: Option<&str>, branch: Option<&str>) {
    if cwd.is_none() && branch.is_none() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 40.0;
        detail::column(ui, "Cwd", cwd, design::VALUE);
        detail::column(ui, "Branch", branch, design::ACCENT);
    });
    ui.add_space(16.0);
}
