use crossterm::event::{KeyCode, KeyModifiers};

use crate::embed::encode::encode_key;

/// A plain character encodes to its UTF-8 bytes.
#[test]
fn plain_char() {
    assert_eq!(encode_key(KeyCode::Char('a'), KeyModifiers::NONE), b"a");
}

/// Enter, Backspace, Tab and Esc map to their control bytes.
#[test]
fn control_keys() {
    assert_eq!(encode_key(KeyCode::Enter, KeyModifiers::NONE), vec![b'\r']);
    assert_eq!(
        encode_key(KeyCode::Backspace, KeyModifiers::NONE),
        vec![0x7f]
    );
    assert_eq!(encode_key(KeyCode::Tab, KeyModifiers::NONE), vec![b'\t']);
    assert_eq!(encode_key(KeyCode::Esc, KeyModifiers::NONE), vec![0x1b]);
}

/// Ctrl-C and Ctrl-D map to 0x03 and 0x04.
#[test]
fn ctrl_letters() {
    assert_eq!(
        encode_key(KeyCode::Char('c'), KeyModifiers::CONTROL),
        vec![3]
    );
    assert_eq!(
        encode_key(KeyCode::Char('d'), KeyModifiers::CONTROL),
        vec![4]
    );
    assert_eq!(
        encode_key(KeyCode::Char('a'), KeyModifiers::CONTROL),
        vec![1]
    );
}

/// Ctrl is case-insensitive for letters.
#[test]
fn ctrl_uppercase_letter() {
    assert_eq!(
        encode_key(KeyCode::Char('C'), KeyModifiers::CONTROL),
        vec![3]
    );
}

/// Arrow keys encode as CSI sequences.
#[test]
fn arrow_keys() {
    assert_eq!(encode_key(KeyCode::Up, KeyModifiers::NONE), b"\x1b[A");
    assert_eq!(encode_key(KeyCode::Down, KeyModifiers::NONE), b"\x1b[B");
    assert_eq!(encode_key(KeyCode::Right, KeyModifiers::NONE), b"\x1b[C");
    assert_eq!(encode_key(KeyCode::Left, KeyModifiers::NONE), b"\x1b[D");
}

/// Navigation keys encode as their CSI sequences.
#[test]
fn navigation_keys() {
    assert_eq!(encode_key(KeyCode::Home, KeyModifiers::NONE), b"\x1b[H");
    assert_eq!(encode_key(KeyCode::PageUp, KeyModifiers::NONE), b"\x1b[5~");
    assert_eq!(encode_key(KeyCode::Delete, KeyModifiers::NONE), b"\x1b[3~");
}

/// Unsupported keys encode to nothing.
#[test]
fn unsupported_key_is_empty() {
    assert!(encode_key(KeyCode::F(5), KeyModifiers::NONE).is_empty());
}
