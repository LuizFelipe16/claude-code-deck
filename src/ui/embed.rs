use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders};
use tui_term::widget::PseudoTerminal;

use crate::embed::pty::EmbeddedSession;

/// Renders the embedded terminal's live screen into the content area.
///
/// The pty is resized to the inner area first so the child redraws to fit.
/// When the child has exited, a closing hint is shown in the title.
///
/// # Arguments
///
/// * `frame` - The ratatui frame to render into.
/// * `area` - Region allotted to the embedded terminal.
/// * `session` - The running embedded session.
/// * `title` - Display title of the underlying session.
pub fn render(frame: &mut Frame, area: Rect, session: &mut EmbeddedSession, title: &str) {
    let running = session.is_running();
    let label = if running {
        format!(" {title} — live · Ctrl-] to exit ")
    } else {
        format!(" {title} — ended · press any key ")
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(label)
        .border_style(border_style(running));
    let inner = block.inner(area);
    let _ = session.resize(inner.height.max(1), inner.width.max(1));
    frame.render_widget(block, area);
    let binding = session.parser();
    let guard = binding.lock().unwrap();
    let widget = PseudoTerminal::new(guard.screen());
    frame.render_widget(widget, inner);
}

/// Returns the border style for the embed given whether it is live.
///
/// # Arguments
///
/// * `running` - Whether the child process is still running.
///
/// # Returns
///
/// Bold green while live, dim once ended.
fn border_style(running: bool) -> Style {
    if running {
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::DIM)
    }
}
