use eframe::egui::{self, Align2, FontId, Pos2, Rect, Sense, Vec2};

use crate::gui::detail::{hairline, label};
use crate::gui::{DeckApp, design};

/// Width of the right-aligned time column in points.
const TIME_COL: f32 = 64.0;
/// Gap between the time column, rail, and event text in points.
const GAP: f32 = 14.0;
/// Radius of an event dot in points.
const DOT_RADIUS: f32 = 3.5;

/// Renders the timeline section: a label and one row per cached line.
///
/// # Arguments
///
/// * `ui` - The egui ui to render into.
/// * `app` - The application state to read.
pub(super) fn render(ui: &mut egui::Ui, app: &DeckApp) {
    hairline(ui);
    label(ui, "Timeline");
    ui.add_space(14.0);
    if app.timeline.is_empty() {
        ui.label(egui::RichText::new("(no timeline)").color(design::CAPTION));
        return;
    }
    for line in &app.timeline {
        entry(ui, line);
    }
}

/// Paints one timeline row: time column, dot on a rail, and event text.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `line` - The raw timeline line, optionally prefixed by `HH:MM`.
fn entry(ui: &mut egui::Ui, line: &str) {
    let (time, text) = split_time(line);
    let width = ui.available_width();
    let font = FontId::monospace(12.0);
    let wrap = (width - TIME_COL - GAP * 2.0 - 1.0).max(40.0);
    let galley = ui
        .painter()
        .layout(text.to_string(), font, design::NAME, wrap);
    let height = galley.size().y.max(16.0) + 14.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    paint_time(ui, rect, time);
    let rail_x = rect.left() + TIME_COL + GAP;
    paint_rail(ui, rect, rail_x);
    ui.painter().galley(
        Pos2::new(rail_x + GAP, rect.top() + 1.0),
        galley,
        design::NAME,
    );
}

/// Paints the right-aligned time column.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `rect` - The row's rectangle.
/// * `time` - The time string, possibly empty.
fn paint_time(ui: &egui::Ui, rect: Rect, time: &str) {
    ui.painter().text(
        Pos2::new(rect.left() + TIME_COL, rect.top() + 2.0),
        Align2::RIGHT_TOP,
        time,
        FontId::monospace(10.5),
        design::CAPTION,
    );
}

/// Paints the vertical rail and the event dot punched out of it.
///
/// # Arguments
///
/// * `ui` - The egui ui to paint into.
/// * `rect` - The row's rectangle.
/// * `x` - The rail's x coordinate.
fn paint_rail(ui: &egui::Ui, rect: Rect, x: f32) {
    let painter = ui.painter();
    let rail = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(1.0, rect.height()));
    painter.rect_filled(rail, 0.0, design::RAIL);
    let center = Pos2::new(x + 0.5, rect.top() + 8.0);
    painter.circle_filled(center, DOT_RADIUS + 1.5, design::CANVAS);
    painter.circle_filled(center, DOT_RADIUS, design::CAPTION);
}

/// Splits a `HH:MM  rest` line into the time and the remaining text.
///
/// # Arguments
///
/// * `line` - The raw timeline line.
///
/// # Returns
///
/// `(time, text)`; `time` is empty when the line has no `HH:MM` prefix.
fn split_time(line: &str) -> (&str, &str) {
    if line.len() >= 7
        && line.as_bytes()[2] == b':'
        && line[..2].bytes().all(|b| b.is_ascii_digit())
        && line[3..5].bytes().all(|b| b.is_ascii_digit())
        && &line[5..7] == "  "
    {
        (&line[..5], line[7..].trim_start())
    } else {
        ("", line)
    }
}
