use vt100::Parser;

use crate::gui::terminal::select::{Selection, extract};

#[test]
fn contains_within_a_single_row() {
    let sel = Selection::new((1, 2), (1, 5));
    assert!(sel.contains(1, 2));
    assert!(sel.contains(1, 5));
    assert!(!sel.contains(1, 6));
    assert!(!sel.contains(0, 3));
}

#[test]
fn contains_spans_rows_end_to_end() {
    let sel = Selection::new((0, 5), (2, 1));
    assert!(!sel.contains(0, 4));
    assert!(sel.contains(0, 6));
    assert!(sel.contains(1, 100));
    assert!(sel.contains(2, 0));
    assert!(!sel.contains(2, 2));
}

#[test]
fn contains_is_order_independent() {
    let forward = Selection::new((0, 1), (0, 4));
    let backward = Selection::new((0, 4), (0, 1));
    assert_eq!(forward.contains(0, 3), backward.contains(0, 3));
}

#[test]
fn extract_pulls_a_single_row() {
    let mut parser = Parser::new(3, 10, 0);
    parser.process(b"hello\r\nworld");
    let sel = Selection::new((0, 0), (0, 4));
    assert_eq!(extract(parser.screen(), sel), "hello");
}

#[test]
fn extract_joins_rows_with_newlines() {
    let mut parser = Parser::new(3, 10, 0);
    parser.process(b"hello\r\nworld");
    let sel = Selection::new((0, 0), (1, 4));
    assert_eq!(extract(parser.screen(), sel), "hello\nworld");
}
