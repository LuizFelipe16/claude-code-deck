use std::sync::atomic::Ordering;

use eframe::egui::{self, Align, Layout, Margin, RichText, Stroke};

use crate::gui::{DeckApp, create, design, detail, panes, sidebar, status, terminal, widgets};

/// Builds a panel frame filled with the canvas colour and padded by `margin`.
///
/// # Arguments
///
/// * `margin` - Inner padding in points on every side.
///
/// # Returns
///
/// The configured [`egui::Frame`].
fn canvas_panel(margin: i8) -> egui::Frame {
    egui::Frame {
        inner_margin: Margin::same(margin),
        fill: design::CANVAS,
        ..Default::default()
    }
}

impl eframe::App for DeckApp {
    /// Draws one frame: top bar, sections list, and the detail pane.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The egui context for this frame.
    /// * `_frame` - The eframe window frame (unused).
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.dirty.swap(false, Ordering::SeqCst) {
            self.refresh();
        }
        // No top bar once terminals open — panes reclaim the full height.
        if self.panes.is_empty() {
            egui::TopBottomPanel::top("bar")
                .exact_height(52.0)
                .frame(top_frame())
                .show(ctx, |ui| top_bar(ui, self));
        }
        let panel = egui::SidePanel::left("sessions-board")
            .frame(canvas_panel(0))
            .default_width(240.0)
            .width_range(180.0..=420.0)
            .resizable(true)
            .show(ctx, |ui| {
                if !self.panes.is_empty() {
                    egui::TopBottomPanel::bottom("sidebar-footer")
                        .frame(footer_frame())
                        .show_inside(ui, |ui| sidebar_footer(ui, self));
                }
                sidebar::render(ui, self);
            });
        let edge = panel.response.rect.right();
        ctx.layer_painter(egui::LayerId::background()).vline(
            edge,
            panel.response.rect.y_range(),
            Stroke::new(1.0, design::HAIRLINE),
        );
        if self.focus_terminal {
            if let Some(key) = self.focused_pane.clone() {
                ctx.memory_mut(|m| m.request_focus(terminal::pane_id(&key)));
            }
            self.focus_terminal = false;
        }
        egui::CentralPanel::default()
            .frame(central_frame(!self.panes.is_empty()))
            .show(ctx, |ui| {
                if self.panes.is_empty() {
                    detail::render(ui, self);
                } else {
                    panes::render(ui, self);
                }
            });
    }
}

/// Builds the top-bar frame: surface-1 fill with a hairline bottom border.
///
/// # Returns
///
/// The configured [`egui::Frame`].
fn top_frame() -> egui::Frame {
    egui::Frame {
        inner_margin: Margin {
            left: 14,
            right: 14,
            top: 0,
            bottom: 0,
        },
        fill: design::SURFACE_1,
        ..Default::default()
    }
}

/// Builds the sidebar footer frame: canvas fill with snug padding.
///
/// # Returns
///
/// The configured [`egui::Frame`].
fn footer_frame() -> egui::Frame {
    egui::Frame {
        inner_margin: Margin {
            left: 8,
            right: 8,
            top: 0,
            bottom: 8,
        },
        fill: design::CANVAS,
        ..Default::default()
    }
}

/// Renders the sidebar footer shown while terminal panes are open.
///
/// A top rule, any transient status hint, a "+ New session" button, and a
/// Close control that exits the focused pane.
///
/// # Arguments
///
/// * `ui` - The egui ui for the sidebar's bottom panel.
/// * `app` - The application state to read and mutate.
fn sidebar_footer(ui: &mut egui::Ui, app: &mut DeckApp) {
    let r = ui.max_rect();
    ui.painter()
        .hline(r.x_range(), r.top(), Stroke::new(1.0, design::DIVIDER));
    ui.add_space(7.0);
    if let Some(msg) = app.status.clone() {
        ui.label(
            RichText::new(msg)
                .size(design::SIZE_CAPTION)
                .color(design::INK_MUTED),
        );
        ui.add_space(4.0);
    }
    create::button_full(ui, app);
    ui.add_space(4.0);
    if widgets::button_full(ui, "\u{2715} Close", widgets::Kind::Danger).clicked() {
        app.request_close_embed = true;
    }
}

/// Builds the central-pane frame: canvas fill with mode-specific padding.
///
/// The detail view pads internally, so the frame only adds the terminal's
/// outer 14px gutter; the detail mode uses no frame margin.
///
/// # Arguments
///
/// * `embedded` - Whether the embedded terminal occupies the pane.
///
/// # Returns
///
/// The configured [`egui::Frame`].
fn central_frame(embedded: bool) -> egui::Frame {
    canvas_panel(if embedded { 14 } else { 0 })
}

/// Renders the top bar: new-section input, Add button, and status line.
///
/// # Arguments
///
/// * `ui` - The egui ui for the top panel.
/// * `app` - The application state to read and mutate.
fn top_bar(ui: &mut egui::Ui, app: &mut DeckApp) {
    let rect = ui.max_rect();
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0, design::HAIRLINE),
    );
    ui.horizontal_centered(|ui| {
        let edit = egui::TextEdit::singleline(&mut app.new_section)
            .hint_text(RichText::new("New section").color(design::CAPTION))
            .desired_width(160.0)
            .background_color(design::BELOW_CANVAS)
            .margin(Margin::symmetric(10, 6));
        ui.add(edit);
        if widgets::button(ui, "Add Section", widgets::Kind::Secondary).clicked()
            && !app.new_section.trim().is_empty()
        {
            app.config.add_section(&app.new_section);
            app.new_section.clear();
            app.save();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            create::button(ui, app);
            ui.add_space(8.0);
            if widgets::button(ui, "\u{1f514} test", widgets::Kind::Secondary).clicked() {
                super::native_notify::send(
                    "claude-deck",
                    "test",
                    "Test notification from claude-deck.",
                    app.notify_icon.as_deref(),
                );
            }
            ui.add_space(8.0);
            voice_test_button(ui, app);
            ui.add_space(12.0);
            status::line(ui, app);
        });
    });
}

/// Renders the microphone-capture-and-recognition debug control: a toggle button,
/// a live peak-level readout while recording, and the finished transcript (or error)
/// once the recognizer delivers it.
///
/// Temporary scaffolding proving `voice::Session` works end to end; Phase 3 replaces
/// it with the real toggle hotkey, focus-lock, and recording indicator.
///
/// # Arguments
///
/// * `ui` - The egui ui for the top panel.
/// * `app` - The application state to read and mutate.
fn voice_test_button(ui: &mut egui::Ui, app: &mut DeckApp) {
    if let Some(result) = app
        .voice_session
        .as_ref()
        .and_then(super::voice::Session::poll)
    {
        app.status = Some(match result {
            Ok(text) => format!("transcript: {text}"),
            Err(err) => format!("recognition error: {err}"),
        });
        app.voice_session = None;
    }
    match &app.voice_session {
        Some(session) if session.is_capturing() => {
            let peak = session.peak();
            if widgets::button(ui, "\u{2715} stop", widgets::Kind::Secondary).clicked() {
                app.voice_session
                    .as_mut()
                    .expect("just matched Some")
                    .stop();
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("peak {peak:.2}"))
                    .size(design::SIZE_CAPTION)
                    .color(design::INK_MUTED),
            );
        }
        Some(_) => {
            ui.label(
                RichText::new("transcribing\u{2026}")
                    .size(design::SIZE_CAPTION)
                    .color(design::INK_MUTED),
            );
        }
        None if widgets::button(ui, "\u{25cf} rec", widgets::Kind::Secondary).clicked() => {
            match super::voice::Session::start(app.ctx.clone()) {
                Ok(session) => app.voice_session = Some(session),
                Err(err) => app.status = Some(format!("could not start capture: {err}")),
            }
        }
        None => {}
    }
}
