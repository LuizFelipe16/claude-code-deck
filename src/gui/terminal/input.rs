use eframe::egui::{self, Key, Modifiers, Rect};

use crate::embed::pty::EmbeddedSession;

/// Forwards mouse-wheel scrolling to the pty as terminal mouse events.
///
/// Full-screen apps (like Claude's TUI) have no terminal scrollback, so
/// scrolling back through the conversation means sending wheel events for
/// the app to interpret. No-op unless the pointer is over `rect` and a
/// scroll occurred this frame.
///
/// # Arguments
///
/// * `ui` - The egui ui whose scroll input is read.
/// * `session` - The session to write the wheel events to.
/// * `rect` - The terminal grid rectangle, for the pointer cell.
/// * `char_w` - Cell width in points.
/// * `line_h` - Cell height in points.
/// * `sgr` - Whether the app requested SGR mouse encoding.
pub(super) fn forward_scroll(
    ui: &egui::Ui,
    session: &mut EmbeddedSession,
    rect: Rect,
    char_w: f32,
    line_h: f32,
    sgr: bool,
) {
    let (hover, delta) = ui.input(|i| (i.pointer.hover_pos(), i.raw_scroll_delta.y));
    if delta.abs() < 1.0 {
        return;
    }
    let ticks = ((delta.abs() / line_h.max(1.0)).ceil() as i32).clamp(1, 4);
    let up = delta > 0.0;
    let (col, row) = match hover {
        Some(pos) if rect.contains(pos) => (
            (((pos.x - rect.min.x) / char_w) as u16).saturating_add(1),
            (((pos.y - rect.min.y) / line_h) as u16).saturating_add(1),
        ),
        _ => (1, 1),
    };
    for _ in 0..ticks {
        let _ = session.send(&wheel_bytes(up, col, row, sgr));
    }
}

/// Encodes a single mouse-wheel event for the pty.
///
/// # Arguments
///
/// * `up` - Scroll direction (true = up / older content).
/// * `col` - 1-based pointer column.
/// * `row` - 1-based pointer row.
/// * `sgr` - Whether to use SGR encoding (else the legacy X10 encoding).
///
/// # Returns
///
/// The byte sequence to send.
fn wheel_bytes(up: bool, col: u16, row: u16, sgr: bool) -> Vec<u8> {
    let button: u16 = if up { 64 } else { 65 };
    if sgr {
        format!("\x1b[<{button};{col};{row}M").into_bytes()
    } else {
        let clamp = |v: u16| 32u8.saturating_add(v.min(223) as u8);
        vec![0x1b, b'[', b'M', clamp(button), clamp(col), clamp(row)]
    }
}

/// Forwards this frame's keyboard events to the pty as terminal bytes.
///
/// Printable input arrives as egui text or IME-commit events (the latter
/// carries dead-key composition, e.g. the Brazilian `'`/`"` keys); special
/// keys and Ctrl combinations are mapped to their control sequences. Close
/// chords (an
/// unmodified `Left` to pop back to the board, and the reserved `Ctrl-]`) are
/// intercepted instead of sent; every other key — including `Esc` — is
/// forwarded, so `Esc` reaches the agent as its normal interrupt rather than
/// closing the view.
///
/// # Arguments
///
/// * `ui` - The egui ui whose input events are read.
/// * `session` - The session to write input to.
///
/// # Returns
///
/// `true` when a close chord was pressed.
pub(super) fn forward(ui: &egui::Ui, session: &mut EmbeddedSession) -> bool {
    let events = ui.input(|i| i.events.clone());
    let mut close = false;
    for event in events {
        match event {
            egui::Event::Text(text) => {
                let typed = printable(&text);
                if !typed.is_empty() {
                    let _ = session.send(typed.as_bytes());
                }
            }
            egui::Event::Ime(egui::ImeEvent::Commit(text)) => {
                let typed = printable(&text);
                if !typed.is_empty() {
                    let _ = session.send(typed.as_bytes());
                }
            }
            egui::Event::Paste(text) => {
                let bracketed = {
                    let binding = session.parser();
                    let guard = binding.lock().unwrap();
                    guard.screen().bracketed_paste()
                };
                let _ = session.send(&paste_bytes(&text, bracketed));
            }
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => {
                if closes(key, modifiers) {
                    close = true;
                } else if let Some(bytes) = key_bytes(key, modifiers) {
                    let _ = session.send(&bytes);
                }
            }
            _ => {}
        }
    }
    close
}

/// Reports whether a key chord closes the terminal instead of being sent.
///
/// An unmodified `Left` pops back to the board and the reserved `Ctrl-]` chord
/// also closes. Neither is forwarded. `Esc` is not a close key, so it stays the
/// agent's own interrupt; a modified `Left` (e.g. with Shift or Alt) is
/// forwarded so it still reaches the agent.
///
/// # Arguments
///
/// * `key` - The pressed key.
/// * `modifiers` - The active modifiers.
///
/// # Returns
///
/// `true` when the chord should close the terminal.
pub(super) fn closes(key: Key, modifiers: Modifiers) -> bool {
    (modifiers.is_none() && key == Key::ArrowLeft) || (modifiers.ctrl && key == Key::CloseBracket)
}

/// Strips control characters from a text event before it is forwarded.
///
/// egui sometimes emits a spurious `Text("\n")` alongside the `Enter` key
/// event; forwarding it makes the child insert a newline on top of the `\r`
/// submit. Special keys (Enter, Tab, …) arrive as key events, so a text event
/// should only ever carry printable characters.
///
/// # Arguments
///
/// * `text` - The text event payload.
///
/// # Returns
///
/// The text with control characters removed.
pub(super) fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// Encodes pasted text for the child, using bracketed paste when enabled.
///
/// When the app turned on bracketed paste (most TUIs, including claude's), the
/// text is wrapped in the paste markers so a multi-line paste lands as one
/// block instead of a run of keystrokes that each submit or move; otherwise it
/// is sent raw. Any embedded paste markers are stripped so pasted content
/// cannot break out of the paste.
///
/// # Arguments
///
/// * `text` - The pasted text.
/// * `bracketed` - Whether the child enabled bracketed-paste mode.
///
/// # Returns
///
/// The bytes to send to the child.
pub(super) fn paste_bytes(text: &str, bracketed: bool) -> Vec<u8> {
    let clean = text.replace("\x1b[200~", "").replace("\x1b[201~", "");
    if !bracketed {
        return clean.into_bytes();
    }
    let mut out = Vec::with_capacity(clean.len() + 12);
    out.extend_from_slice(b"\x1b[200~");
    out.extend_from_slice(clean.as_bytes());
    out.extend_from_slice(b"\x1b[201~");
    out
}

/// Maps a special or modified key to its terminal byte sequence.
///
/// Returns `None` for plain printable keys, which arrive as text events and
/// must not be sent twice. `Shift-Tab` maps to the back-tab sequence `ESC[Z`,
/// which apps like claude use (e.g. to cycle the permission mode).
///
/// # Arguments
///
/// * `key` - The pressed key.
/// * `modifiers` - Active modifiers.
///
/// # Returns
///
/// The bytes to send, or `None` when the key is handled as text.
pub(super) fn key_bytes(key: Key, modifiers: Modifiers) -> Option<Vec<u8>> {
    if modifiers.ctrl
        && let Some(letter) = ctrl_letter(key)
    {
        return Some(vec![letter - b'a' + 1]);
    }
    if key == Key::Tab && modifiers.shift {
        return Some(b"\x1b[Z".to_vec());
    }
    let bytes: &[u8] = match key {
        Key::Enter => b"\r",
        Key::Backspace => &[0x7f],
        Key::Tab => b"\t",
        Key::Escape => &[0x1b],
        Key::ArrowUp => b"\x1b[A",
        Key::ArrowDown => b"\x1b[B",
        Key::ArrowRight => b"\x1b[C",
        Key::ArrowLeft => b"\x1b[D",
        Key::Home => b"\x1b[H",
        Key::End => b"\x1b[F",
        Key::PageUp => b"\x1b[5~",
        Key::PageDown => b"\x1b[6~",
        Key::Delete => b"\x1b[3~",
        _ => return None,
    };
    Some(bytes.to_vec())
}

/// Returns the lowercase ASCII letter for a letter key, else `None`.
///
/// # Arguments
///
/// * `key` - The pressed key.
///
/// # Returns
///
/// The letter byte (`b'a'..=b'z'`), or `None` for non-letter keys.
fn ctrl_letter(key: Key) -> Option<u8> {
    let name = key.name();
    let bytes = name.as_bytes();
    if bytes.len() == 1 && bytes[0].is_ascii_alphabetic() {
        Some(bytes[0].to_ascii_lowercase())
    } else {
        None
    }
}
