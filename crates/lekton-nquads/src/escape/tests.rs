//! The escape sequences.

use crate::{
    cursor::Cursor,
    enclosed::Enclosed,
    error::{Fault, defect::Defect},
    escape::read_escape,
};
use std::{format, string::String};

/// Reads one escape sequence.
fn read(text: &str, within: Enclosed) -> Result<char, Fault> {
    read_escape(&mut Cursor::new(text), within)
}

/// A numeric escape with the digits given.
fn numeric(letter: char, digits: &str) -> String {
    format!("\\{letter}{digits}")
}

#[test]
fn a_literal_has_eight_short_escapes() {
    for (letter, character) in [
        ('t', '\t'),
        ('b', '\u{8}'),
        ('n', '\n'),
        ('r', '\r'),
        ('f', '\u{C}'),
        ('"', '"'),
        ('\'', '\''),
        ('\\', '\\'),
    ] {
        let text = format!("\\{letter}");
        assert_eq!(read(&text, Enclosed::Literal), Ok(character));
        assert_eq!(read(&text, Enclosed::Iri), Err(Fault::new(Defect::Escape(Enclosed::Iri), 0..2)));
    }
}

#[test]
fn no_other_letter_is_an_escape() {
    for letter in ('\0'..='\u{FF}').filter(|letter| !"tbnrf\"'\\uU\n\r".contains(*letter)) {
        let text = format!("\\{letter}");
        assert_eq!(
            read(&text, Enclosed::Literal),
            Err(Fault::new(Defect::Escape(Enclosed::Literal), 0..text.len()))
        );
    }
    for text in ["\\", "\\\n", "\\\r\n"] {
        assert_eq!(read(text, Enclosed::Literal), Err(Fault::new(Defect::Escape(Enclosed::Literal), 0..1)));
    }
}

#[test]
fn a_numeric_escape_names_a_character() {
    for (letter, digits, character) in [
        ('u', "0041", 'A'),
        ('u', "00e9", 'é'),
        ('u', "00E9", 'é'),
        ('u', "0000", '\0'),
        ('u', "D7FF", '\u{D7FF}'),
        ('u', "E000", '\u{E000}'),
        ('u', "FFFF", '\u{FFFF}'),
        ('U', "00000041", 'A'),
        ('U', "0001F600", '😀'),
        ('U', "0010FFFF", '\u{10FFFF}'),
    ] {
        for within in [Enclosed::Iri, Enclosed::Literal] {
            assert_eq!(read(&numeric(letter, digits), within), Ok(character), "{digits}");
        }
    }
}

#[test]
fn a_short_numeric_escape_takes_four_digits() {
    let text = numeric('u', "00411");
    let mut cursor = Cursor::new(&text);
    assert_eq!(read_escape(&mut cursor, Enclosed::Literal), Ok('A'));
    assert_eq!(cursor.rest(), "1");
}

#[test]
fn surrogates_and_numbers_beyond_unicode_name_no_character() {
    for (letter, digits) in [
        ('u', "D800"),
        ('u', "DBFF"),
        ('u', "DC00"),
        ('u', "DFFF"),
        ('U', "0000D800"),
        ('U', "00110000"),
        ('U', "FFFFFFFF"),
    ] {
        let text = numeric(letter, digits);
        assert_eq!(read(&text, Enclosed::Literal), Err(Fault::new(Defect::NoCharacter, 0..text.len())), "{digits}");
    }
}

#[test]
fn a_numeric_escape_ends_at_the_first_character_that_is_no_digit() {
    for (letter, digits, valid) in [
        ('u', "", 0),
        ('u', "004", 3),
        ('u', "00g1", 2),
        ('u', "+041", 0),
        ('u', "004\"", 3),
        ('u', "00４1", 2),
        ('U', "0000004", 7),
        ('U', "0000WXYZ", 4),
    ] {
        let fault = Fault::new(Defect::Escape(Enclosed::Literal), 0..2 + valid);
        assert_eq!(read(&numeric(letter, digits), Enclosed::Literal), Err(fault), "{digits}");
    }
}
