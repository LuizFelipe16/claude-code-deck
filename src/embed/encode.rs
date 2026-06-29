use crossterm::event::{KeyCode, KeyModifiers};

/// Encodes a crossterm key into the bytes a terminal child expects.
///
/// Covers the common set: printable characters, Ctrl-letters, Enter,
/// Backspace, Tab, Esc, and the arrow/navigation keys as CSI sequences.
/// Unsupported keys (function keys, etc.) return an empty vector.
///
/// # Arguments
///
/// * `code` - The pressed key.
/// * `mods` - Active modifier keys.
///
/// # Returns
///
/// The bytes to write to the pty; empty when the key is not encodable.
pub fn encode_key(code: KeyCode, mods: KeyModifiers) -> Vec<u8> {
    let ctrl = mods.contains(KeyModifiers::CONTROL);
    match code {
        KeyCode::Char(c) if ctrl => ctrl_byte(c),
        KeyCode::Char(c) => c.to_string().into_bytes(),
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Backspace => vec![0x7f],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::BackTab => b"\x1b[Z".to_vec(),
        KeyCode::Esc => vec![0x1b],
        KeyCode::Up => b"\x1b[A".to_vec(),
        KeyCode::Down => b"\x1b[B".to_vec(),
        KeyCode::Right => b"\x1b[C".to_vec(),
        KeyCode::Left => b"\x1b[D".to_vec(),
        KeyCode::Home => b"\x1b[H".to_vec(),
        KeyCode::End => b"\x1b[F".to_vec(),
        KeyCode::PageUp => b"\x1b[5~".to_vec(),
        KeyCode::PageDown => b"\x1b[6~".to_vec(),
        KeyCode::Delete => b"\x1b[3~".to_vec(),
        _ => Vec::new(),
    }
}

/// Encodes a Ctrl-modified character as its control byte.
///
/// Letters map to 0x01..0x1a; the handful of standard control symbols map
/// to their canonical codes; anything else falls back to the raw character.
///
/// # Arguments
///
/// * `c` - The character pressed with Ctrl held.
///
/// # Returns
///
/// The control byte sequence.
fn ctrl_byte(c: char) -> Vec<u8> {
    let lower = c.to_ascii_lowercase();
    match lower {
        'a'..='z' => vec![(lower as u8) - b'a' + 1],
        ' ' | '@' => vec![0],
        '[' => vec![0x1b],
        '\\' => vec![0x1c],
        ']' => vec![0x1d],
        '^' => vec![0x1e],
        '_' => vec![0x1f],
        _ => c.to_string().into_bytes(),
    }
}
