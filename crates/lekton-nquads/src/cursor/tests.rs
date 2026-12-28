//! Moving through a text.

use crate::cursor::Cursor;

#[test]
fn position_counts_the_bytes_that_were_read() {
    let mut cursor = Cursor::new("é b");
    assert_eq!((cursor.position(), cursor.rest()), (0, "é b"));
    assert_eq!(cursor.take(2), Some("é"));
    assert_eq!((cursor.position(), cursor.rest()), (2, " b"));
    assert_eq!(cursor.since(0), 0..2);
}

#[test]
fn take_stays_where_a_character_or_the_text_does_not_end() {
    let mut cursor = Cursor::new("é");
    assert_eq!(cursor.take(1), None);
    assert_eq!(cursor.take(3), None);
    assert_eq!(cursor.position(), 0);
}

#[test]
fn pass_reads_only_the_character_it_was_given() {
    let mut cursor = Cursor::new(".x");
    assert!(!cursor.pass('x'));
    assert!(cursor.pass('.'));
    assert_eq!(cursor.rest(), "x");
}

#[test]
fn blanks_are_spaces_and_tabs() {
    for (text, rest) in [(" \t x", "x"), ("\n", "\n"), ("\u{A0}x", "\u{A0}x"), ("\u{B}", "\u{B}"), ("", "")] {
        let mut cursor = Cursor::new(text);
        cursor.skip_blanks();
        assert_eq!(cursor.rest(), rest);
    }
}

#[test]
fn the_next_statement_comes_after_line_breaks_blanks_and_comments() {
    for (text, rest) in [("x", "x"), ("\n\r\n \t\r x", "x"), ("# one\n# two\r#three\r\n\tx", "x"), ("#\nx # y", "x # y")] {
        let mut cursor = Cursor::new(text);
        assert!(cursor.skip_to_statement(), "{text:?}");
        assert_eq!(cursor.rest(), rest);
    }
    for text in ["", " ", "\n", "# comment", "#", " # comment\n\n"] {
        let mut cursor = Cursor::new(text);
        assert!(!cursor.skip_to_statement(), "{text:?}");
        assert_eq!(cursor.position(), text.len());
    }
}
