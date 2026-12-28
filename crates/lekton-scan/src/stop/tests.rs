//! The bytes at which each search stops, held to the productions they come from.

use crate::{
    byte_set::{ByteSet, holds},
    find_escape_candidate,
    find_iri_stop,
    find_line_break,
    find_string_stop,
    label::{LabelStop, reference},
    stop::{EscapeCandidate, IriStop, LineBreak, StringStop},
};
use std::string::String;

/// Checks that `S` holds exactly the bytes that `contains` accepts.
fn assert_holds<S: ByteSet>(contains: impl Fn(u8) -> bool) {
    for byte in 0..=u8::MAX {
        assert_eq!(holds(S::MEMBERS, byte), contains(byte), "{byte:#04x}");
    }
}

#[test]
fn the_iri_set_is_what_iriref_excludes() {
    assert_holds::<IriStop>(|byte| byte <= 0x20 || b"<>\"{}|^`\\".contains(&byte));
}

#[test]
fn the_string_set_is_what_string_literal_quote_excludes() {
    assert_holds::<StringStop>(|byte| matches!(byte, 0x22 | 0x5C | 0x0A | 0x0D));
}

#[test]
fn the_line_set_is_eol() {
    assert_holds::<LineBreak>(|byte| matches!(byte, 0x0D | 0x0A));
}

#[test]
fn the_escape_set_is_the_first_byte_of_every_character_with_an_escape() {
    // The characters with an `ECHAR` or `UCHAR` in canonical N-Quads. The `Char` production of XML 1.1 excludes U+0000, the
    // surrogates, U+FFFE and U+FFFF.
    let mut escaped = [false; 256];
    for character in ('\0'..='\u{1F}').chain(['"', '\\', '\u{7F}', '\u{FFFE}', '\u{FFFF}']) {
        escaped[usize::from(String::from(character).as_bytes()[0])] = true;
    }
    assert_holds::<EscapeCandidate>(|byte| escaped[usize::from(byte)]);
}

#[test]
fn the_label_set_is_every_byte_but_the_ascii_characters_of_a_label() {
    assert_holds::<LabelStop>(|byte| !(byte.is_ascii() && (reference::ends(char::from(byte)) || byte == b'.')));
}

#[test]
fn an_iri_stops_at_its_end_at_an_escape_and_at_a_byte_it_cannot_hold() {
    assert_eq!(find_iri_stop(b"http://example.com/a> ."), Some(20));
    assert_eq!(find_iri_stop(br"http://example.com/\u0061> ."), Some(19));
    assert_eq!(find_iri_stop(b"http://example.com/a b> ."), Some(20));
    assert_eq!(find_iri_stop("http://example.com/ž/日本語".as_bytes()), None);
    assert_eq!(find_iri_stop(b""), None);
}

#[test]
fn a_string_stops_at_its_end_at_an_escape_and_at_a_line_break() {
    assert_eq!(find_string_stop(b"a <b> 'c'\t{d}\" ."), Some(13));
    assert_eq!(find_string_stop(br#"say \"hello\"" ."#), Some(4));
    assert_eq!(find_string_stop(b"first\r\nsecond\""), Some(5));
    assert_eq!(find_string_stop("žiadny koniec".as_bytes()), None);
}

#[test]
fn a_line_breaks_at_a_line_feed_and_at_a_carriage_return() {
    assert_eq!(find_line_break(b"a\nb\rc"), Some(1));
    assert_eq!(find_line_break(b"a\rb\nc"), Some(1));
    assert_eq!(find_line_break("a\u{B}\u{C}\u{85}\u{2028}".as_bytes()), None);
}

#[test]
fn text_stops_at_the_first_character_that_may_need_an_escape() {
    assert_eq!(find_escape_candidate("plain text, 'quoted' <b>"), None);
    assert_eq!(find_escape_candidate("say \"hello\""), Some(4));
    assert_eq!(find_escape_candidate("a\u{7F}"), Some(1));
    assert_eq!(find_escape_candidate("日本\u{FFFE}"), Some(6));
    assert_eq!(find_escape_candidate("日本\u{F000}"), Some(6));
    assert_eq!(find_escape_candidate("日本\u{E000}\u{10FFFE}"), None);
}
