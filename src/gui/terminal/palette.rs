use eframe::egui::Color32;
use vt100::{Cell, Color};

use crate::gui::design;

/// Resolves a cell's foreground and background to egui colors.
///
/// Honors bold (brightened) and dim/faint (faded foreground) intensity, the
/// inverse attribute, and a cursor override (which swaps foreground and
/// background so the cursor cell reads as a block). Without dim handling,
/// faint placeholder text (e.g. claude's input suggestions) renders at full
/// brightness and looks like real filled input.
///
/// # Arguments
///
/// * `cell` - The vt100 cell, or `None` for an empty grid position.
/// * `on_cursor` - Whether the terminal cursor is on this cell.
///
/// # Returns
///
/// The `(foreground, background)` colors to render the cell with.
pub(super) fn cell_colors(cell: Option<&Cell>, on_cursor: bool) -> (Color32, Color32) {
    let default_fg = Color32::from_gray(220);
    let default_bg = design::CANVAS;
    let bold = cell.map(Cell::bold).unwrap_or(false);
    let (mut fg, mut bg) = match cell {
        Some(cell) => (
            convert(cell.fgcolor(), default_fg, bold),
            convert(cell.bgcolor(), default_bg, false),
        ),
        None => (default_fg, default_bg),
    };
    if cell.map(Cell::dim).unwrap_or(false) {
        fg = fg.gamma_multiply(0.5);
    }
    if cell.map(Cell::inverse).unwrap_or(false) {
        std::mem::swap(&mut fg, &mut bg);
    }
    if on_cursor {
        std::mem::swap(&mut fg, &mut bg);
    }
    (fg, bg)
}

/// Converts a vt100 color to an egui color.
///
/// When `bold` is set a standard ANSI color (index 0-7) is brightened to its
/// bright variant (8-15) and the default foreground is lifted toward white,
/// matching how terminals render bold text.
///
/// # Arguments
///
/// * `color` - The vt100 color.
/// * `default` - The color to use for `Color::Default`.
/// * `bold` - Whether the cell is bold.
///
/// # Returns
///
/// The egui color.
pub(super) fn convert(color: Color, default: Color32, bold: bool) -> Color32 {
    match color {
        Color::Default if bold => Color32::from_gray(255),
        Color::Default => default,
        Color::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        Color::Idx(idx) => indexed(if bold && idx < 8 { idx + 8 } else { idx }),
    }
}

/// Maps an xterm 256-color index to an RGB egui color.
///
/// 0–15 are the standard ANSI palette, 16–231 the 6×6×6 color cube, and
/// 232–255 the grayscale ramp.
///
/// # Arguments
///
/// * `idx` - The color index.
///
/// # Returns
///
/// The egui color.
fn indexed(idx: u8) -> Color32 {
    const BASE: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (205, 49, 49),
        (13, 188, 121),
        (229, 229, 16),
        (36, 114, 200),
        (188, 63, 188),
        (17, 168, 205),
        (229, 229, 229),
        (102, 102, 102),
        (241, 76, 76),
        (35, 209, 139),
        (245, 245, 67),
        (59, 142, 234),
        (214, 112, 214),
        (41, 184, 219),
        (255, 255, 255),
    ];
    match idx {
        0..=15 => {
            let (r, g, b) = BASE[idx as usize];
            Color32::from_rgb(r, g, b)
        }
        16..=231 => {
            let i = idx - 16;
            let steps = [0u8, 95, 135, 175, 215, 255];
            let r = steps[(i / 36) as usize];
            let g = steps[((i / 6) % 6) as usize];
            let b = steps[(i % 6) as usize];
            Color32::from_rgb(r, g, b)
        }
        _ => {
            let v = 8 + (idx - 232) * 10;
            Color32::from_gray(v)
        }
    }
}
