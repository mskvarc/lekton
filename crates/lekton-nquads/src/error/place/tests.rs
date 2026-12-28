//! Lines and columns.

use crate::error::place::Place;

#[test]
fn a_line_ends_at_each_kind_of_line_break() {
    for (text, line) in [
        ("x", 1),
        ("\nx", 2),
        ("\rx", 2),
        ("\r\nx", 2),
        ("\n\rx", 3),
        ("\r\rx", 3),
        ("\r\n\r\nx", 3),
        ("\r\r\nx", 3),
        ("a\nb\n\nx", 4),
    ] {
        let offset = text.find('x').unwrap();
        assert_eq!(Place::of(text, offset), Place { line, column: 1 }, "{text:?}");
    }
}

#[test]
fn a_column_counts_characters() {
    assert_eq!(Place::of("abx", 2), Place { line: 1, column: 3 });
    assert_eq!(Place::of("é😀x", 6), Place { line: 1, column: 3 });
    assert_eq!(Place::of("é\né\tx", 6), Place { line: 2, column: 3 });
    assert_eq!(Place::of("e\u{301}x", 3), Place { line: 1, column: 3 });
}

#[test]
fn a_place_can_be_a_line_break_or_the_end_of_the_text() {
    assert_eq!(Place::of("", 0), Place { line: 1, column: 1 });
    assert_eq!(Place::of("ab", 2), Place { line: 1, column: 3 });
    assert_eq!(Place::of("ab\n", 3), Place { line: 2, column: 1 });
    assert_eq!(Place::of("ab\r\ncd", 2), Place { line: 1, column: 3 });
    assert_eq!(Place::of("ab\n\ncd", 3), Place { line: 2, column: 1 });
}
