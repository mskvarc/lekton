//! IRIs and lexical forms between their delimiters.

use crate::{
    cursor::Cursor,
    enclosed::{Enclosed, MOST_ADDED_ROOM, ROOM_AFTER_ESCAPE},
    error::{Fault, defect::Defect},
};
use alloc::borrow::Cow;
use proptest::prelude::{ProptestConfig, any, prop_assert, prop_assert_eq, proptest};
use std::{format, string::String};

/// Reads one token and gives it with what is left.
fn read(enclosed: Enclosed, text: &str) -> Result<(Cow<'_, str>, &str), Fault> {
    let mut cursor = Cursor::new(text);
    enclosed.read(&mut cursor).map(|read| (read, cursor.rest()))
}

#[test]
fn text_without_escapes_is_borrowed() {
    for (enclosed, text, expected) in [
        (Enclosed::Iri, "<http://example.com/é> .", "http://example.com/é"),
        (Enclosed::Iri, "<> .", ""),
        (Enclosed::Literal, "\"a <b> 'c' # d\te\" .", "a <b> 'c' # d\te"),
        (Enclosed::Literal, "\"\" .", ""),
        (Enclosed::Literal, "\"\0\u{7F}\u{FFFF}\u{10FFFF}\" .", "\0\u{7F}\u{FFFF}\u{10FFFF}"),
    ] {
        let (read, rest) = read(enclosed, text).unwrap();
        assert!(matches!(read, Cow::Borrowed(read) if read == expected), "{text}");
        assert_eq!(rest, " .");
    }
}

#[test]
fn escapes_are_replaced_wherever_they_stand() {
    for (text, expected) in [
        (r#""\n""#, "\n"),
        (r#""\n\n""#, "\n\n"),
        (r#""a\tb""#, "a\tb"),
        (r#""\"a\"""#, "\"a\""),
        (r#""\\""#, "\\"),
        (r#""é\\é""#, "é\\é"),
    ] {
        assert_eq!(read(Enclosed::Literal, text).unwrap(), (Cow::from(expected), ""), "{text}");
    }
}

/// The bytes that the text of a token with an escape has room for.
fn room(source: &str) -> usize {
    match read(Enclosed::Literal, source).unwrap() {
        (Cow::Owned(text), _) => text.capacity(),
        (Cow::Borrowed(text), _) => panic!("{text} was borrowed"),
    }
}

#[test]
fn a_long_text_before_the_first_escape_gets_a_bounded_room_on_top() {
    let plain = "a".repeat(3 * MOST_ADDED_ROOM);
    let source = format!("\"{plain}\\n\" .\n{plain}");
    assert_eq!(room(&source), plain.len() + MOST_ADDED_ROOM + ROOM_AFTER_ESCAPE);
}

#[test]
fn a_text_never_has_more_room_than_its_source_is_long() {
    let plain = "a".repeat(1000);
    for source in [
        r#""\n""#.into(),
        format!("\"{plain}\\n\""),
        format!("\"\\n{plain}\\n\""),
        format!("\"{plain}\\n{plain}{plain}\\n{plain}\""),
        format!("\"{}\"", "\\n".repeat(1000)),
        format!("\"{}\"", "\\U0010FFFF".repeat(1000)),
    ] {
        assert!(room(&source) <= source.len(), "{} of {}", room(&source), source.len());
    }
}

#[test]
fn a_token_ends_on_its_line() {
    for (enclosed, text, length) in [
        (Enclosed::Iri, "<", 1),
        (Enclosed::Iri, "<http://example.com/", 20),
        (Enclosed::Iri, "<http://example.com/\n>", 20),
        (Enclosed::Iri, "<http://example.com/\r>", 20),
        (Enclosed::Literal, "\"", 1),
        (Enclosed::Literal, "\"é", 3),
        (Enclosed::Literal, "\"a\n\"", 2),
        (Enclosed::Literal, "\"a\r\n\"", 2),
        (Enclosed::Literal, "\"a\\t\n\"", 4),
    ] {
        assert_eq!(read(enclosed, text), Err(Fault::new(Defect::Unterminated(enclosed), 0..length)), "{text:?}");
    }
}

#[test]
fn an_iri_refuses_the_characters_that_its_production_leaves_out() {
    for character in ('\0'..=' ')
        .chain(['<', '"', '{', '}', '|', '^', '`'])
        .filter(|character| !matches!(character, '\n' | '\r'))
    {
        let text = format!("<a{character}>");
        assert_eq!(read(Enclosed::Iri, &text), Err(Fault::new(Defect::IriCharacter(character), 2..3)));
    }
}

/// The text between two quotes as `STRING_LITERAL_QUOTE` spells it, with every character that has a short escape escaped.
fn escaped(text: &str) -> String {
    let mut token = String::from("\"");
    for character in text.chars() {
        match character {
            '\n' => token.push_str(r"\n"),
            '\r' => token.push_str(r"\r"),
            '\t' => token.push_str(r"\t"),
            '\u{8}' => token.push_str(r"\b"),
            '\u{C}' => token.push_str(r"\f"),
            '"' | '\'' | '\\' => token.extend(['\\', character]),
            other => token.push(other),
        }
    }
    token + "\""
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 6 } else { 256 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn a_literal_reads_as_the_text_that_was_escaped(text in any::<String>()) {
        let token = escaped(&text);
        let (read, rest) = read(Enclosed::Literal, &token).unwrap();
        if let Cow::Owned(read) = &read {
            prop_assert!(read.capacity() <= token.len());
        }
        prop_assert_eq!((read, rest), (Cow::from(text), ""));
    }

    #[test]
    fn reading_never_panics(text in any::<String>()) {
        for enclosed in [Enclosed::Iri, Enclosed::Literal] {
            let _ = read(enclosed, &format!("<{text}"));
        }
    }
}
