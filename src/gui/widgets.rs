use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Sense, Stroke, StrokeKind, Vec2};

use crate::gui::design;

/// Visual kind of a toolbar / action button.
#[derive(Clone, Copy)]
pub(super) enum Kind {
    /// Filled cyan with dark ink — the single primary action.
    Primary,
    /// Surface-1 fill with a hairline border — neutral actions.
    Secondary,
    /// Transparent with a failed-red label and border — destructive, resting.
    Danger,
    /// Filled failed-red — the armed second click of a destructive action.
    DangerConfirm,
    /// Transparent with a cyan label and border — an active, non-destructive state
    /// (e.g. recording in progress). Same outline structure as `Danger`, cyan instead
    /// of red: this state isn't a warning, so it shouldn't read as one.
    Live,
}

/// Paints a label button of the given `kind` and returns its response.
///
/// Height 30, radius 6, a 12pt label; fill, border, and ink follow the kind and
/// the hover state. Painted manually so each kind keeps its exact palette.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `label` - The button label.
/// * `kind` - The button's visual kind.
///
/// # Returns
///
/// The button's interaction [`egui::Response`].
pub(super) fn button(ui: &mut egui::Ui, label: &str, kind: Kind) -> egui::Response {
    let text_w = ui.fonts(|f| {
        f.layout_no_wrap(
            label.to_owned(),
            FontId::monospace(design::SIZE_VALUE),
            Color32::WHITE,
        )
        .size()
        .x
    });
    sized(ui, label, kind, text_w + 28.0)
}

/// Paints a full-width button of the given `kind`, filling the available width.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `label` - The button label.
/// * `kind` - The button's visual kind.
///
/// # Returns
///
/// The button's interaction [`egui::Response`].
pub(super) fn button_full(ui: &mut egui::Ui, label: &str, kind: Kind) -> egui::Response {
    sized(ui, label, kind, ui.available_width())
}

/// Paints a button of the given `kind` at an explicit `width`.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `label` - The button label.
/// * `kind` - The button's visual kind.
/// * `width` - The button width in points.
///
/// # Returns
///
/// The button's interaction [`egui::Response`].
fn sized(ui: &mut egui::Ui, label: &str, kind: Kind, width: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    let hovered = response.hovered();
    let (fill, border, ink) = palette(kind, hovered);
    let painter = ui.painter();
    let r = CornerRadius::same(design::R_BUTTON);
    if let Some(fill) = fill {
        painter.rect_filled(rect, r, fill);
    }
    if let Some(border) = border {
        painter.rect_stroke(rect, r, Stroke::new(1.0, border), StrokeKind::Inside);
    }
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(design::SIZE_VALUE),
        ink,
    );
    response
}

/// Resolves `(fill, border, ink)` for a button kind and hover state.
///
/// # Arguments
///
/// * `kind` - The button's visual kind.
/// * `hovered` - Whether the pointer is over the button.
///
/// # Returns
///
/// The optional fill, optional border, and ink colours.
fn palette(kind: Kind, hovered: bool) -> (Option<Color32>, Option<Color32>, Color32) {
    match kind {
        Kind::Primary => {
            let fill = if hovered {
                design::ACCENT_HOVER
            } else {
                design::ACCENT
            };
            (Some(fill), None, design::TERM_HEADER)
        }
        Kind::Secondary => {
            let fill = if hovered {
                design::SURFACE_2
            } else {
                design::SURFACE_1
            };
            (Some(fill), Some(design::BORDER), design::INK)
        }
        Kind::Danger => {
            let fill = hovered.then_some(design::HOVER_UNSEL);
            let border = if hovered {
                design::GLYPH_FAILED
            } else {
                design::BORDER
            };
            (fill, Some(border), design::GLYPH_FAILED)
        }
        Kind::DangerConfirm => (Some(design::GLYPH_FAILED), None, design::CANVAS),
        Kind::Live => {
            let fill = hovered.then_some(design::HOVER_UNSEL);
            let border = if hovered {
                design::ACCENT_HOVER
            } else {
                design::BORDER
            };
            (fill, Some(border), design::ACCENT)
        }
    }
}
