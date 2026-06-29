use eframe::egui::{self, Align, Layout, Margin, RichText, Sense, Vec2};

use crate::gui::{DeckApp, design, widgets};

mod badge;
mod fields;
mod timeline;

/// Renders the detail pane for the selected session.
///
/// Shows the title and state badge, the action buttons, an editable title and
/// section mover, the read-only fields, and the cached timeline tail. With no
/// selection it shows a hint.
///
/// # Arguments
///
/// * `ui` - The egui ui for the central panel.
/// * `app` - The application state to read and mutate.
pub(super) fn render(ui: &mut egui::Ui, app: &mut DeckApp) {
    if app.selected_session().is_none() {
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new("Select a session on the left")
                    .size(design::SIZE_ROW)
                    .color(design::INK_MUTED),
            );
        });
        return;
    }
    let frame = egui::Frame {
        inner_margin: Margin {
            left: 24,
            right: 24,
            top: 22,
            bottom: 32,
        },
        ..Default::default()
    };
    egui::ScrollArea::vertical().show(ui, |ui| {
        frame.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            header(ui, app);
            buttons(ui, app);
            fields::editors(ui, app);
            fields::read_only(ui, app);
            timeline::render(ui, app);
        });
    });
}

/// Paints the title and the coloured state-badge row.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `app` - The application state to read.
fn header(ui: &mut egui::Ui, app: &DeckApp) {
    let session = app.selected_session().unwrap();
    let state = session.state;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.label(
            RichText::new(design::glyph(state))
                .size(design::SIZE_GLYPH)
                .color(design::glyph_color(state)),
        );
        ui.label(
            RichText::new(&session.title)
                .size(design::SIZE_TITLE)
                .color(design::INK),
        );
        badge::chip(ui, session);
    });
    ui.add_space(16.0);
}

/// Renders the primary (App) and secondary (Terminal) action buttons.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `app` - The application state to read and mutate.
fn buttons(ui: &mut egui::Ui, app: &mut DeckApp) {
    let (session_id, title, is_alive, job_short, cwd) = {
        let s = app.selected_session().unwrap();
        (
            s.session_id.clone(),
            s.title.clone(),
            s.is_alive,
            s.job_short.clone(),
            s.cwd.clone().unwrap_or_default(),
        )
    };
    let verb = if is_alive { "Attach" } else { "Resume" };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if widgets::button(
            ui,
            &format!("\u{25b6} {verb} in App"),
            widgets::Kind::Primary,
        )
        .clicked()
        {
            app.open_embed();
        }
        if widgets::button(
            ui,
            &format!("\u{29c9} {verb} in Terminal"),
            widgets::Kind::Secondary,
        )
        .clicked()
        {
            match super::open::open_in_terminal(is_alive, job_short.as_deref(), &session_id, &cwd) {
                Ok(()) => app.status = Some(format!("opened {title} in Terminal")),
                Err(err) => app.status = Some(err),
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            remove_button(ui, app, &session_id);
        });
    });
    ui.add_space(24.0);
}

/// Draws the "remove from board" button with a two-click confirm.
///
/// The first click arms the confirm (relabelling the button); the second hides
/// the session in claude-deck's config and rescans. The hide is reversible and
/// never touches `~/.claude`.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `app` - The application state to read and mutate.
/// * `session_id` - The selected session's id.
fn remove_button(ui: &mut egui::Ui, app: &mut DeckApp, session_id: &str) {
    let (label, kind) = if app.confirm_hide {
        ("Click again to remove", widgets::Kind::DangerConfirm)
    } else {
        ("\u{2715} Remove from board", widgets::Kind::Danger)
    };
    if widgets::button(ui, label, kind).clicked() {
        if app.confirm_hide {
            app.config.hide(session_id);
            app.confirm_hide = false;
            app.save();
            app.refresh();
        } else {
            app.confirm_hide = true;
        }
    }
}

/// Draws a 1px in-pane hairline across the content width with margins.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
pub(super) fn hairline(ui: &mut egui::Ui) {
    ui.add_space(14.0);
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, design::DIVIDER);
    ui.add_space(14.0);
}

/// Draws a small uppercase field label.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `text` - The label text, uppercased for display.
pub(super) fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .size(10.0)
            .color(design::LABEL),
    );
}

/// Renders one labelled value as a vertical column, skipping `None`.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `name` - The field label.
/// * `value` - The field value, skipped when `None`.
/// * `color` - The value colour.
pub(super) fn column(ui: &mut egui::Ui, name: &str, value: Option<&str>, color: egui::Color32) {
    let Some(value) = value else {
        return;
    };
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        label(ui, name);
        ui.label(RichText::new(value).size(12.0).color(color));
    });
}
