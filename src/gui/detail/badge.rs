use eframe::egui::{self, CornerRadius, FontId, Pos2, Sense, Stroke, StrokeKind, Vec2};

use crate::data::jobs::JobState;
use crate::data::snapshot::Session;
use crate::gui::design;

/// Paints the state badge as a bordered chip in the state's semantic hue.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `session` - The selected session.
pub(super) fn chip(ui: &mut egui::Ui, session: &Session) {
    let color = design::glyph_color(session.state);
    let font = FontId::monospace(design::SIZE_LABEL);
    let galley = ui.fonts(|f| f.layout_no_wrap(text(session).to_uppercase(), font, color));
    let pad_x = 8.0;
    let h = 20.0;
    let w = galley.size().x + pad_x * 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        CornerRadius::same(design::R_CHIP),
        Stroke::new(1.0, color),
        StrokeKind::Inside,
    );
    let gy = rect.center().y - galley.size().y / 2.0;
    painter.galley(Pos2::new(rect.left() + pad_x, gy), galley, color);
}

/// Builds the badge text: state name plus foreground/stale markers.
///
/// # Arguments
///
/// * `session` - The selected session.
///
/// # Returns
///
/// The badge string.
fn text(session: &Session) -> String {
    let mut badge = state_name(session.state).to_string();
    if session.is_foreground {
        badge.push_str(" \u{b7} fg");
    }
    if matches!(session.state, JobState::Blocked | JobState::Working) && !session.is_alive {
        badge.push_str(" \u{b7} stale");
    }
    badge
}

/// Returns the lowercase display name of a state.
///
/// # Arguments
///
/// * `state` - The session lifecycle state.
///
/// # Returns
///
/// The state name shown in the badge.
fn state_name(state: JobState) -> &'static str {
    match state {
        JobState::Blocked => "blocked",
        JobState::Working => "working",
        JobState::Idle => "idle",
        JobState::Done => "done",
        JobState::Failed => "failed",
        JobState::Stopped => "stopped",
        JobState::Other => "other",
    }
}
