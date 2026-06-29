use eframe::egui::{self, RichText};

use crate::data::jobs::JobState;
use crate::gui::{DeckApp, design};

/// Renders the right-aligned status line or a transient save error.
///
/// # Arguments
///
/// * `ui` - The right-to-left ui for the status area.
/// * `app` - The application state to read.
pub(super) fn line(ui: &mut egui::Ui, app: &DeckApp) {
    if let Some(err) = &app.status {
        ui.label(
            RichText::new(err)
                .size(design::SIZE_CAPTION)
                .color(design::INK_MUTED),
        );
        return;
    }
    // The status area is a right-to-left layout, so adding states in reverse
    // makes them read working · blocked · idle · done from left to right.
    for state in [
        JobState::Done,
        JobState::Idle,
        JobState::Blocked,
        JobState::Working,
    ] {
        let n = count_of(app, state);
        ui.label(
            RichText::new(format!("{} {n}", design::glyph(state)))
                .size(design::SIZE_VALUE)
                .color(design::glyph_color(state)),
        );
    }
}

/// Counts the snapshot's sessions in a given lifecycle state.
///
/// # Arguments
///
/// * `app` - The application state to read.
/// * `state` - The state to count.
///
/// # Returns
///
/// The number of sessions in `state`.
fn count_of(app: &DeckApp, state: JobState) -> usize {
    app.snapshot
        .sessions
        .iter()
        .filter(|s| s.state == state)
        .count()
}
