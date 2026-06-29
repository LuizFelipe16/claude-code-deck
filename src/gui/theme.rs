use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, TextStyle, Vec2,
};

use crate::gui::design;

/// The single scarce accent — terminal cyan — for selection, focus, links.
pub(super) const ACCENT: Color32 = design::ACCENT;

/// Applies the Framer-inspired terminal theme to the whole window.
///
/// A near-black canvas with a charcoal surface-lift hierarchy, a binary
/// ink/ink-muted text scale, rounded widgets on generous 5px-based spacing,
/// hairline borders, and cyan as the only scarce chromatic accent. Type
/// stays monospace to keep the terminal identity.
///
/// # Arguments
///
/// * `ctx` - The egui context to style.
pub(super) fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    let mut style = (*ctx.style()).clone();
    // JetBrains Mono type scale (px): title 15, row/terminal 13, body/value 12,
    // button 12, small label 10. One family, the grid is the identity.
    style.text_styles = [
        (TextStyle::Heading, FontId::new(15.0, FontFamily::Monospace)),
        (TextStyle::Body, FontId::new(12.0, FontFamily::Monospace)),
        (
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        ),
        (TextStyle::Button, FontId::new(12.0, FontFamily::Monospace)),
        (TextStyle::Small, FontId::new(10.0, FontFamily::Monospace)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.interact_size.y = 28.0;
    style.visuals = visuals();
    ctx.set_style(style);
}

/// Registers JetBrains Mono as the primary monospace and proportional font.
///
/// The whole UI is themed to the Monospace family and the embedded terminal
/// draws in it too, so placing JetBrains Mono at the front of that family
/// applies it everywhere. egui's bundled fonts stay behind it as fallbacks
/// for glyphs JetBrains Mono lacks (box drawing, emoji).
///
/// # Returns
///
/// Font definitions with JetBrains Mono inserted ahead of the defaults.
fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let name = "JetBrainsMono".to_owned();
    fonts.font_data.insert(
        name.clone(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/JetBrainsMono-Regular.ttf"
        ))),
    );
    for family in [FontFamily::Monospace, FontFamily::Proportional] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.clone());
    }
    fonts
}

/// Builds the dark canvas visuals with the surface-lift hierarchy.
///
/// # Returns
///
/// The configured [`egui::Visuals`].
fn visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = design::CANVAS;
    visuals.window_fill = design::CANVAS;
    visuals.faint_bg_color = design::SURFACE_1;
    visuals.extreme_bg_color = design::BELOW_CANVAS;
    visuals.override_text_color = Some(design::INK);
    visuals.hyperlink_color = design::ACCENT;
    visuals.window_stroke = Stroke::new(1.0, design::BORDER);
    visuals.window_corner_radius = CornerRadius::same(design::R_WINDOW);
    visuals.menu_corner_radius = CornerRadius::same(design::R_CARD);
    // The single allowed elevation — reserved for popovers and the context menu.
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(128),
    };
    visuals.selection.bg_fill = design::ACCENT_DIM;
    visuals.selection.stroke = Stroke::new(1.0, design::ACCENT);
    style_widgets(&mut visuals);
    visuals
}

/// Styles each widget state for the surface-lift, rounded look.
///
/// Hierarchy is carried by surface lift (canvas → surface-1 → surface-2),
/// not by chromatic fills; the cyan accent only marks the active state.
///
/// # Arguments
///
/// * `visuals` - The visuals whose widget styles are set.
fn style_widgets(visuals: &mut egui::Visuals) {
    let radius = CornerRadius::same(design::R_BUTTON);
    let w = &mut visuals.widgets;
    w.noninteractive.bg_fill = design::CANVAS;
    w.noninteractive.fg_stroke = Stroke::new(1.0, design::INK);
    w.noninteractive.corner_radius = radius;

    w.inactive.weak_bg_fill = design::SURFACE_1;
    w.inactive.bg_fill = design::SURFACE_1;
    w.inactive.fg_stroke = Stroke::new(1.0, design::INK);
    w.inactive.corner_radius = radius;

    w.hovered.weak_bg_fill = design::SURFACE_2;
    w.hovered.bg_fill = design::SURFACE_2;
    w.hovered.fg_stroke = Stroke::new(1.0, design::INK);
    w.hovered.bg_stroke = Stroke::new(1.0, design::BORDER);
    w.hovered.corner_radius = radius;

    w.active.weak_bg_fill = design::ACCENT_DIM;
    w.active.bg_fill = design::ACCENT_DIM;
    w.active.fg_stroke = Stroke::new(1.0, design::INK);
    w.active.bg_stroke = Stroke::new(1.0, design::ACCENT);
    w.active.corner_radius = radius;

    w.open.weak_bg_fill = design::SURFACE_1;
    w.open.bg_fill = design::SURFACE_1;
    w.open.corner_radius = radius;
}
