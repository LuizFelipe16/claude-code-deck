use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::{AppState, PromptKind};

/// Renders the open inline prompt on the status bar line.
///
/// Text prompts show their label and buffer followed by a block cursor;
/// the delete confirmation shows the section name and a y/n hint instead.
/// Renders nothing when no prompt is open.
///
/// # Arguments
///
/// * `frame` - The ratatui frame to render into.
/// * `area` - Region allotted to the status bar.
/// * `app` - Current application state.
pub fn render(frame: &mut Frame, area: Rect, app: &AppState) {
    let Some(prompt) = &app.prompt else {
        return;
    };
    let text = match prompt.kind {
        PromptKind::NewSection => format!("new section: {}█", prompt.buffer),
        PromptKind::RenameSession => format!("rename session: {}█", prompt.buffer),
        PromptKind::RenameSection => format!("rename section: {}█", prompt.buffer),
        PromptKind::ConfirmDeleteSection => {
            format!("delete section {}? y/n", section_name(app, &prompt.target))
        }
    };
    frame.render_widget(Paragraph::new(Line::raw(text)), area);
}

/// Looks up a section's display name by id, falling back to the id.
///
/// # Arguments
///
/// * `app` - Current application state.
/// * `section_id` - Id of the section.
///
/// # Returns
///
/// The display name, or `section_id` itself when unknown.
fn section_name<'a>(app: &'a AppState, section_id: &'a str) -> &'a str {
    app.config
        .sections
        .iter()
        .find(|s| s.id == section_id)
        .map(|s| s.name.as_str())
        .unwrap_or(section_id)
}
