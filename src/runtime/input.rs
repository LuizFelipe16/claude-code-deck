use std::sync::mpsc;

use crossterm::event::{self, Event as CtEvent, KeyEvent, KeyEventKind};

use crate::runtime::Event;

/// Spawns the keyboard thread forwarding raw key events to the event loop.
///
/// Raw [`KeyEvent`]s are sent (not pre-mapped) so the loop can route them to
/// the board or encode them for the embedded terminal depending on mode.
///
/// # Arguments
///
/// * `tx` - Channel into the main event loop.
pub fn spawn(tx: mpsc::Sender<Event>) {
    std::thread::spawn(move || read_loop(tx));
}

/// Forwards key presses until the channel closes.
///
/// # Arguments
///
/// * `tx` - Channel into the main event loop.
fn read_loop(tx: mpsc::Sender<Event>) {
    while let Ok(ev) = event::read() {
        if let CtEvent::Key(key) = ev
            && key.kind == KeyEventKind::Press
            && tx.send(Event::Key(key)).is_err()
        {
            return;
        }
    }
}

/// Maps a crossterm key event onto a board [`Input`], when it has one.
///
/// # Arguments
///
/// * `key` - The raw key event.
///
/// # Returns
///
/// The board input, or `None` for keys the board ignores.
pub fn map_board_key(key: KeyEvent) -> Option<crate::app::Input> {
    use crate::app::Input;
    use crossterm::event::KeyCode;
    match key.code {
        KeyCode::Char(c) => Some(Input::Char(c)),
        KeyCode::Up => Some(Input::Up),
        KeyCode::Down => Some(Input::Down),
        KeyCode::Tab => Some(Input::Tab),
        KeyCode::Enter => Some(Input::Enter),
        KeyCode::Esc => Some(Input::Esc),
        KeyCode::Backspace => Some(Input::Backspace),
        _ => None,
    }
}
