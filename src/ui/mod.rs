use ratatui::Frame;

use crate::app::{AppState, Mode};
use crate::embed::pty::EmbeddedSession;

pub mod content;
pub mod embed;
pub mod help;
pub mod layout;
pub mod prompt;
pub mod sidebar;
pub mod statusbar;

#[cfg(test)]
mod tests;

/// Draws one full frame: sidebar, content (or embedded terminal) and bar.
///
/// In [`Mode::Embedded`] with a live session, the content pane shows the
/// embedded terminal instead of the session detail. The help overlay, when
/// open, renders centered over everything.
///
/// # Arguments
///
/// * `frame` - The ratatui frame to render into.
/// * `app` - Current application state.
/// * `embed` - The embedded session, when one is open.
pub fn draw(frame: &mut Frame, app: &AppState, embed: Option<&mut EmbeddedSession>) {
    let areas = layout::split(frame.area());
    sidebar::render(frame, areas.sidebar, app);
    match (app.mode, embed) {
        (Mode::Embedded, Some(session)) => {
            let title = app
                .selected_session()
                .map(|s| s.title.as_str())
                .unwrap_or("session");
            embed::render(frame, areas.content, session, title);
        }
        _ => content::render(frame, areas.content, app),
    }
    statusbar::render(frame, areas.statusbar, app);
    if app.help_open {
        help::render(frame, frame.area());
    }
}
