use eframe::egui;

use crate::gui::DeckApp;

/// Launches the claude-deck desktop window.
///
/// # Returns
///
/// The eframe run result; `Err` only when the window cannot be created.
pub fn run() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([960.0, 600.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "claude-deck",
        options,
        Box::new(|cc| Ok(Box::new(DeckApp::new(cc.egui_ctx.clone())))),
    )
}
