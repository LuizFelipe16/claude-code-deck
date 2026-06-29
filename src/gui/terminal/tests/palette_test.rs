use eframe::egui::Color32;
use vt100::{Color, Parser};

use crate::gui::terminal::palette::{cell_colors, convert};

#[test]
fn dim_attribute_fades_the_foreground() {
    let mut parser = Parser::new(1, 4, 0);
    parser.process(b"\x1b[2mA\x1b[22mB");
    let screen = parser.screen();
    let (dim_fg, _) = cell_colors(screen.cell(0, 0), false);
    let (normal_fg, _) = cell_colors(screen.cell(0, 1), false);
    assert_ne!(dim_fg, normal_fg);
    assert!(dim_fg.r() < normal_fg.r());
}

#[test]
fn bold_brightens_a_standard_ansi_color() {
    let plain = convert(Color::Idx(1), Color32::WHITE, false);
    let bold = convert(Color::Idx(1), Color32::WHITE, true);
    assert_ne!(plain, bold);
    assert_eq!(bold, convert(Color::Idx(9), Color32::WHITE, false));
}

#[test]
fn bold_leaves_bright_indices_and_rgb_unchanged() {
    assert_eq!(
        convert(Color::Idx(12), Color32::WHITE, true),
        convert(Color::Idx(12), Color32::WHITE, false)
    );
    assert_eq!(
        convert(Color::Rgb(10, 20, 30), Color32::WHITE, true),
        Color32::from_rgb(10, 20, 30)
    );
}

#[test]
fn bold_lifts_the_default_foreground() {
    let default = Color32::from_gray(220);
    assert_eq!(convert(Color::Default, default, false), default);
    assert_eq!(
        convert(Color::Default, default, true),
        Color32::from_gray(255)
    );
}
