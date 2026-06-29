use eframe::egui::{
    self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::gui::design;

/// Height of a section header band in points.
const HEIGHT: f32 = 28.0;
/// Horizontal padding inside a section header in points.
const PAD_X: f32 = 12.0;

/// Paints a clickable section header band and reports a fold toggle.
///
/// The header is a recessed band with hairline rules, a fold caret, the
/// uppercased section name, and a bordered count pill; hovering lifts the band
/// and brightens the caret and name. Clicking anywhere on it toggles the fold.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `name` - The section's display name.
/// * `count` - Number of sessions in the section.
/// * `folded` - Whether the section is currently folded.
///
/// # Returns
///
/// `true` when the header was clicked.
pub(super) fn header(ui: &mut egui::Ui, name: &str, count: usize, folded: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, HEIGHT), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    let bg = if hovered {
        design::HEADER_HOVER
    } else {
        design::SECTION_BG
    };
    painter.rect_filled(rect, 0.0, bg);
    let rule = Stroke::new(1.0, design::HAIRLINE);
    painter.hline(rect.x_range(), rect.top(), rule);
    painter.hline(rect.x_range(), rect.bottom(), rule);
    let mid = rect.center().y;
    let caret = if folded { '\u{25b8}' } else { '\u{25be}' };
    let caret_color = if hovered {
        design::INK_MUTED
    } else {
        design::LABEL
    };
    painter.text(
        Pos2::new(rect.left() + PAD_X, mid),
        Align2::LEFT_CENTER,
        caret,
        FontId::monospace(12.0),
        caret_color,
    );
    let name_color = if hovered { design::INK } else { design::NAME };
    painter.text(
        Pos2::new(rect.left() + PAD_X + 16.0, mid),
        Align2::LEFT_CENTER,
        name.to_uppercase(),
        FontId::monospace(design::SIZE_SECTION),
        name_color,
    );
    pill(ui, rect, count);
    response.clicked()
}

/// Paints the right-aligned, bordered count pill at the trailing edge.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `rect` - The header's full rectangle.
/// * `count` - The session count shown in the pill.
fn pill(ui: &egui::Ui, rect: Rect, count: usize) {
    let font = FontId::monospace(design::SIZE_CAPTION);
    let galley = ui
        .painter()
        .layout_no_wrap(count.to_string(), font, design::CAPTION);
    let pad_x = 6.0;
    let h = 18.0;
    let w = galley.size().x + pad_x * 2.0;
    let right = rect.right() - PAD_X;
    let chip = Rect::from_min_size(
        Pos2::new(right - w, rect.center().y - h / 2.0),
        Vec2::new(w, h),
    );
    let painter = ui.painter();
    painter.rect_stroke(
        chip,
        CornerRadius::same(design::R_CHIP),
        Stroke::new(1.0, design::BORDER),
        StrokeKind::Inside,
    );
    let gy = chip.center().y - galley.size().y / 2.0;
    painter.galley(Pos2::new(chip.left() + pad_x, gy), galley, design::CAPTION);
}
