use eframe::egui::Color32;

use crate::data::jobs::JobState;

/// Window and content-pane background, the darkest in-window surface.
pub(super) const CANVAS: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
/// One lift above canvas: top bar, selected row, secondary buttons, badges.
pub(super) const SURFACE_1: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
/// Two lifts above canvas: the "Add" button fill, the highest lift.
pub(super) const SURFACE_2: Color32 = Color32::from_rgb(0x32, 0x32, 0x32);
/// Hairline panel and section separators.
pub(super) const HAIRLINE: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
/// Primary text colour.
pub(super) const INK: Color32 = Color32::from_rgb(0xf0, 0xf0, 0xf0);
/// Secondary text colour in the binary ink scale.
pub(super) const INK_MUTED: Color32 = Color32::from_rgb(0x99, 0x99, 0x99);
/// The single scarce cyan accent.
pub(super) const ACCENT: Color32 = Color32::from_rgb(0x29, 0xb8, 0xdb);
/// Lifted cyan for the hovered primary button (accent +8% lightness).
pub(super) const ACCENT_HOVER: Color32 = Color32::from_rgb(0x45, 0xc3, 0xe4);
/// OS chrome / terminal base, one step below canvas.
pub(super) const BELOW_CANVAS: Color32 = Color32::from_rgb(0x12, 0x12, 0x12);
/// Terminal header background.
pub(super) const TERM_HEADER: Color32 = Color32::from_rgb(0x0d, 0x0d, 0x0d);
/// In-pane divider colour.
pub(super) const DIVIDER: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1c);
/// Input and button border colour, also the window border.
pub(super) const BORDER: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2a);
/// Field label colour.
pub(super) const LABEL: Color32 = Color32::from_rgb(0x77, 0x77, 0x77);
/// Caption and count-pill colour.
pub(super) const CAPTION: Color32 = Color32::from_rgb(0x6a, 0x6a, 0x6a);
/// Read-only field value colour.
pub(super) const VALUE: Color32 = Color32::from_rgb(0xd8, 0xd8, 0xd8);
/// Unselected session-row title colour.
pub(super) const TITLE_UNSEL: Color32 = Color32::from_rgb(0xc4, 0xc4, 0xc4);
/// Section-name colour.
pub(super) const NAME: Color32 = Color32::from_rgb(0xcf, 0xcf, 0xcf);
/// Hover background for an unselected session row.
pub(super) const HOVER_UNSEL: Color32 = Color32::from_rgb(0x1e, 0x1e, 0x1e);
/// Hover background for a selected session row.
pub(super) const HOVER_SEL: Color32 = Color32::from_rgb(0x28, 0x28, 0x28);
/// Hover background for a section header.
pub(super) const HEADER_HOVER: Color32 = Color32::from_rgb(0x1b, 0x1b, 0x1b);
/// Section-header band background, recessed below the rows' canvas.
pub(super) const SECTION_BG: Color32 = Color32::from_rgb(0x10, 0x10, 0x10);
/// Timeline rail colour.
pub(super) const RAIL: Color32 = Color32::from_rgb(0x23, 0x23, 0x23);
/// Terminal-header separator-dot colour.
pub(super) const SEP: Color32 = Color32::from_rgb(0x2f, 0x2f, 0x2f);

/// Glyph colour for a blocked (needs-input) session.
pub(super) const GLYPH_BLOCKED: Color32 = Color32::from_rgb(0xd0, 0x8a, 0x7d);
/// Glyph colour for an idle session.
pub(super) const GLYPH_IDLE: Color32 = Color32::from_rgb(0x8a, 0x8a, 0x8a);
/// Glyph colour for a done session.
pub(super) const GLYPH_DONE: Color32 = Color32::from_rgb(0x7f, 0xb0, 0x8e);
/// Glyph colour for a failed session.
pub(super) const GLYPH_FAILED: Color32 = Color32::from_rgb(0xc4, 0x7c, 0x6f);

/// Dim cyan fill behind selected text and active widgets.
pub(super) const ACCENT_DIM: Color32 = Color32::from_rgb(0x10, 0x3a, 0x46);

/// Corner radius for the app window.
pub(super) const R_WINDOW: u8 = 10;
/// Corner radius for cards, menus, and popovers.
pub(super) const R_CARD: u8 = 8;
/// Corner radius for buttons.
pub(super) const R_BUTTON: u8 = 6;
/// Corner radius for chips, pills, inputs, and badges.
pub(super) const R_CHIP: u8 = 4;

/// Type-scale size (pt): window / detail pane title.
pub(super) const SIZE_TITLE: f32 = 15.0;
/// Type-scale size (pt): small uppercase label.
pub(super) const SIZE_LABEL: f32 = 10.0;
/// Type-scale size (pt): section-header name.
pub(super) const SIZE_SECTION: f32 = 12.0;
/// Type-scale size (pt): session-row title.
pub(super) const SIZE_ROW: f32 = 13.0;
/// Type-scale size (pt): body / value / button label.
pub(super) const SIZE_VALUE: f32 = 12.0;
/// Type-scale size (pt): caption / count pill.
pub(super) const SIZE_CAPTION: f32 = 11.0;
/// Status-glyph size (pt) — kept large for at-a-glance legibility.
pub(super) const SIZE_GLYPH: f32 = 16.0;

/// Returns the status glyph for a session state.
///
/// # Arguments
///
/// * `state` - The session lifecycle state.
///
/// # Returns
///
/// A single-character status glyph.
pub(super) fn glyph(state: JobState) -> char {
    match state {
        JobState::Blocked => '\u{25cf}',
        JobState::Working => '\u{25d0}',
        JobState::Idle => '\u{25cb}',
        JobState::Done => '\u{2713}',
        JobState::Failed => '\u{2717}',
        JobState::Stopped | JobState::Other => '\u{25a0}',
    }
}

/// Returns the semantic glyph colour for a session state.
///
/// # Arguments
///
/// * `state` - The session lifecycle state.
///
/// # Returns
///
/// The muted colour the state glyph is painted in.
pub(super) fn glyph_color(state: JobState) -> Color32 {
    match state {
        JobState::Blocked => GLYPH_BLOCKED,
        JobState::Working => ACCENT,
        JobState::Done => GLYPH_DONE,
        JobState::Failed => GLYPH_FAILED,
        JobState::Idle | JobState::Stopped | JobState::Other => GLYPH_IDLE,
    }
}
