//! The escapes of a literal (RDF Dataset Canonicalization appendix A).

use core::{
    fmt::{self, Write},
    str,
};
use lekton_scan::find_escape_candidate;

/// The number of plain bytes in a row from which on a search is faster than a look at each byte.
const SEARCHED_RUN: usize = 8;

/// The size of the buffer for text whose escapes stand close together.
const BUFFER_SIZE: usize = 256;

/// Writes the text of a literal with the escapes that the canonical form asks for, and with no other.
pub(super) fn write_escaped(text: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (mut rest, mut candidates) = (text, 0_usize);
    while let Some(at) = find_escape_candidate(rest) {
        // A candidate is the first byte of a character, so the text can be split there.
        let (plain, candidate) = rest.split_at_checked(at).ok_or(fmt::Error)?;
        f.write_str(plain)?;
        // Most literals have few escapes, so the first one alone does not pay for the buffer.
        let is_close = candidates > 0 && at < SEARCHED_RUN && candidate.bytes().take(2).all(|byte| echar(byte).is_some() || is_plain(byte));
        rest = if is_close {
            write_close_escapes(candidate, f)?
        } else {
            write_first(candidate, f)?
        };
        candidates += 1;
    }
    f.write_str(rest)
}

/// Writes the first character of a text and returns the text after it.
fn write_first<'a>(text: &'a str, f: &mut fmt::Formatter<'_>) -> Result<&'a str, fmt::Error> {
    let mut characters = text.chars();
    if let Some(character) = characters.next() {
        write_character(character, f)?;
    }
    Ok(characters.as_str())
}

/// Writes the beginning of a text whose escapes stand close together, and returns the text after it.
///
/// It looks at each byte and hands over the result in one piece, because a search and two calls of the formatter for each
/// escape cost more. It ends after [`SEARCHED_RUN`] plain bytes in a row, before a byte that is neither plain nor has an
/// `ECHAR`, and when the buffer is full. The first byte has to be plain or have an `ECHAR`, or nothing is written.
fn write_close_escapes<'a>(text: &'a str, f: &mut fmt::Formatter<'_>) -> Result<&'a str, fmt::Error> {
    let mut buffer = [0; BUFFER_SIZE];
    let (mut written, mut read, mut plain_run) = (0, 0, 0);
    for byte in text.bytes() {
        let Some(room) = buffer.get_mut(written..).and_then(<[u8]>::first_chunk_mut::<2>) else {
            break;
        };
        if let Some(escape) = echar(byte).and_then(|escape| escape.as_bytes().first_chunk::<2>()) {
            *room = *escape;
            written += 2;
            plain_run = 0;
        } else if is_plain(byte) && plain_run < SEARCHED_RUN {
            let [first, _] = room;
            *first = byte;
            written += 1;
            plain_run += 1;
        } else {
            break;
        }
        read += 1;
    }
    let escaped = buffer.get(..written).and_then(|bytes| str::from_utf8(bytes).ok()).ok_or(fmt::Error)?;
    f.write_str(escaped)?;
    text.get(read..).ok_or(fmt::Error)
}

/// Whether a byte is a printable ASCII character. The two of them with an `ECHAR` have to be asked for first.
const fn is_plain(byte: u8) -> bool {
    matches!(byte, b' '..=b'~')
}

/// The `ECHAR` of a character that has one.
const fn echar(byte: u8) -> Option<&'static str> {
    match byte {
        0x08 => Some("\\b"),
        b'\t' => Some("\\t"),
        b'\n' => Some("\\n"),
        0x0C => Some("\\f"),
        b'\r' => Some("\\r"),
        b'"' => Some("\\\""),
        b'\\' => Some("\\\\"),
        _ => None,
    }
}

/// Writes one character, escaped if it has to be.
///
/// The characters with a `UCHAR` are the control characters without an `ECHAR`, U+007F, and the two that the `Char`
/// production of XML 1.1 leaves out of the ones a string can hold.
fn write_character(character: char, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if let Some(escape) = u8::try_from(character).ok().and_then(echar) {
        return f.write_str(escape);
    }
    match character {
        '\0'..='\u{1F}' | '\u{7F}' | '\u{FFFE}' | '\u{FFFF}' => write_uchar(character, f),
        other => f.write_char(other),
    }
}

/// Writes a character up to U+FFFF as `\u` and four hexadecimal digits in capitals.
fn write_uchar(character: char, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let code = u32::from(character);
    let escape = [b'\\', b'u', hex_digit(code >> 12), hex_digit(code >> 8), hex_digit(code >> 4), hex_digit(code)];
    f.write_str(str::from_utf8(&escape).map_err(|_| fmt::Error)?)
}

/// The hexadecimal digit of the lowest four bits.
const fn hex_digit(number: u32) -> u8 {
    let [.., low] = number.to_be_bytes();
    match low & 0xF {
        digit @ 0..=9 => b'0' + digit,
        digit => b'A' - 10 + digit,
    }
}
