use eframe::egui::{Key, Modifiers};

use crate::gui::terminal::input::{closes, key_bytes, paste_bytes, printable};

#[test]
fn shift_tab_sends_back_tab() {
    let shift = Modifiers {
        shift: true,
        ..Default::default()
    };
    assert_eq!(key_bytes(Key::Tab, shift), Some(b"\x1b[Z".to_vec()));
}

#[test]
fn plain_tab_sends_a_tab() {
    assert_eq!(
        key_bytes(Key::Tab, Modifiers::default()),
        Some(b"\t".to_vec())
    );
}

#[test]
fn paste_wraps_in_brackets_when_enabled() {
    assert_eq!(paste_bytes("hello", true), b"\x1b[200~hello\x1b[201~");
}

#[test]
fn paste_is_raw_when_not_bracketed() {
    assert_eq!(paste_bytes("hello", false), b"hello");
}

#[test]
fn paste_strips_embedded_end_marker() {
    assert_eq!(paste_bytes("x\x1b[201~y", true), b"\x1b[200~xy\x1b[201~");
}

#[test]
fn printable_drops_newline_text() {
    assert_eq!(printable("\n"), "");
    assert_eq!(printable("\r\n"), "");
}

#[test]
fn printable_keeps_typed_characters() {
    assert_eq!(printable("hello"), "hello");
    assert_eq!(printable("caf\u{e9}"), "caf\u{e9}");
}

#[test]
fn printable_strips_embedded_controls_only() {
    assert_eq!(printable("a\nb\tc"), "abc");
}

#[test]
fn plain_left_arrow_closes() {
    assert!(closes(Key::ArrowLeft, Modifiers::default()));
}

#[test]
fn ctrl_close_bracket_closes() {
    let mods = Modifiers {
        ctrl: true,
        ..Default::default()
    };
    assert!(closes(Key::CloseBracket, mods));
}

#[test]
fn modified_left_arrow_does_not_close() {
    let mods = Modifiers {
        shift: true,
        ..Default::default()
    };
    assert!(!closes(Key::ArrowLeft, mods));
}

#[test]
fn plain_right_arrow_does_not_close() {
    assert!(!closes(Key::ArrowRight, Modifiers::default()));
}

#[test]
fn plain_esc_does_not_close() {
    assert!(!closes(Key::Escape, Modifiers::default()));
}
