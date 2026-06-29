use eframe::egui::{
    self, Align, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::gui::design;
use crate::gui::sidebar::RowData;

/// Height of a session row in points.
const HEIGHT: f32 = 34.0;
/// Horizontal padding inside a row in points.
const PAD_X: f32 = 12.0;
/// Width of the fixed glyph cell in points.
const GLYPH_CELL: f32 = 14.0;
/// Gap between the glyph cell and the title in points.
const GAP: f32 = 8.0;
/// Width of the cyan selection cap in points.
const CAP_W: f32 = 2.0;

/// Paints a session row and returns its interaction response.
///
/// Rows sit on a 4px rhythm: a fixed glyph cell, an 8px gap, the ellipsised
/// title, and an optional stale chip. Hovering lifts to a rounded fill;
/// selection lifts to surface-1 with a 2px cyan inset cap and rounded trailing
/// corners — content stays put, so selecting never reflows the row.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `data` - The session's row data.
/// * `selected` - Whether this row is the selected session.
/// * `scroll_into_view` - Whether to scroll this row into the visible area.
///
/// # Returns
///
/// The row's interaction [`egui::Response`], so the caller can read the click
/// and attach a context menu.
pub(super) fn session(
    ui: &mut egui::Ui,
    data: &RowData,
    selected: bool,
    scroll_into_view: bool,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, HEIGHT), Sense::click());
    if scroll_into_view {
        ui.scroll_to_rect(rect, Some(Align::Center));
    }
    let hovered = response.hovered();
    paint_fill(ui, rect, selected, hovered);
    let mid = rect.center().y;
    let glyph_x = rect.left() + PAD_X + GLYPH_CELL / 2.0;
    ui.painter().text(
        Pos2::new(glyph_x, mid),
        Align2::CENTER_CENTER,
        design::glyph(data.state),
        FontId::monospace(design::SIZE_GLYPH),
        design::glyph_color(data.state),
    );
    let tag_w = if data.stale {
        paint_stale(ui, rect, mid)
    } else {
        0.0
    };
    let start = rect.left() + PAD_X + GLYPH_CELL + GAP;
    paint_title(ui, rect, mid, start, tag_w, data, selected || hovered);
    response
}

/// Fills the row per selection and hover state with the rounded treatment.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `rect` - The row's rectangle.
/// * `selected` - Whether the row is selected.
/// * `hovered` - Whether the pointer is over the row.
fn paint_fill(ui: &egui::Ui, rect: Rect, selected: bool, hovered: bool) {
    let painter = ui.painter();
    if selected {
        let fill = if hovered {
            design::HOVER_SEL
        } else {
            design::SURFACE_1
        };
        let radius = CornerRadius {
            nw: 0,
            sw: 0,
            ne: design::R_CHIP,
            se: design::R_CHIP,
        };
        painter.rect_filled(rect, radius, fill);
        let cap = Rect::from_min_size(rect.min, Vec2::new(CAP_W, rect.height()));
        painter.rect_filled(cap, 0.0, design::ACCENT);
    } else if hovered {
        painter.rect_filled(
            rect,
            CornerRadius::same(design::R_CHIP),
            design::HOVER_UNSEL,
        );
    }
}

/// Paints the ellipsised session title, clipped to the available width.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `rect` - The row's rectangle.
/// * `mid` - The row's vertical centre.
/// * `start` - The title's left x.
/// * `tag_w` - Width consumed by the trailing stale tag, if any.
/// * `data` - The session's row data.
/// * `bright` - Whether the title uses the bright ink (selected or hovered).
fn paint_title(
    ui: &egui::Ui,
    rect: Rect,
    mid: f32,
    start: f32,
    tag_w: f32,
    data: &RowData,
    bright: bool,
) {
    let avail = rect.right() - PAD_X - tag_w - start;
    let color = if bright {
        design::INK
    } else {
        design::TITLE_UNSEL
    };
    let font = FontId::monospace(design::SIZE_ROW);
    let text = ellipsize(ui, &data.title, font.clone(), avail.max(0.0));
    ui.painter().text(
        Pos2::new(start, mid),
        Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
}

/// Paints the trailing stale chip and returns the width it consumed.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `rect` - The row's rectangle.
/// * `mid` - The row's vertical centre.
///
/// # Returns
///
/// The total horizontal space the chip and its leading gap occupy.
fn paint_stale(ui: &egui::Ui, rect: Rect, mid: f32) -> f32 {
    let font = FontId::monospace(10.0);
    let galley = ui
        .painter()
        .layout_no_wrap("stale".to_string(), font, design::CAPTION);
    let pad_x = 5.0;
    let h = 16.0;
    let w = galley.size().x + pad_x * 2.0;
    let right = rect.right() - PAD_X;
    let chip = Rect::from_min_size(Pos2::new(right - w, mid - h / 2.0), Vec2::new(w, h));
    let painter = ui.painter();
    painter.rect_stroke(
        chip,
        CornerRadius::same(design::R_CHIP),
        Stroke::new(1.0, design::BORDER),
        StrokeKind::Inside,
    );
    let gy = chip.center().y - galley.size().y / 2.0;
    painter.galley(Pos2::new(chip.left() + pad_x, gy), galley, design::CAPTION);
    w + 8.0
}

/// Truncates `text` with an ellipsis so it fits within `max_width`.
///
/// # Arguments
///
/// * `ui` - The egui ui, for font metrics.
/// * `text` - The full title text.
/// * `font` - The font the title is painted in.
/// * `max_width` - The width budget in points.
///
/// # Returns
///
/// The original text, or a truncated copy ending in an ellipsis.
fn ellipsize(ui: &egui::Ui, text: &str, font: FontId, max_width: f32) -> String {
    let fits = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_string(), font.clone(), design::INK)
            .size()
            .x
            <= max_width
    };
    if fits(text) {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 1 {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>() + "\u{2026}";
        if fits(&candidate) {
            return candidate;
        }
    }
    "\u{2026}".to_string()
}
