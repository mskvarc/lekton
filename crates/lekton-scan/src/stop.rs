//! The searches of the line syntaxes and of the canonical writer, each with the set of bytes it stops at.

use crate::{byte_set::ByteSet, kernel};
use core::ops::RangeInclusive;

/// Every ASCII byte that `IRIREF` does not take as itself.
pub(crate) struct IriStop;

impl ByteSet for IriStop {
    const MEMBERS: &'static [RangeInclusive<u8>] = &[
        0x00..=b' ',
        b'"'..=b'"',
        b'<'..=b'<',
        b'>'..=b'>',
        b'\\'..=b'\\',
        b'^'..=b'^',
        b'`'..=b'`',
        b'{'..=b'}',
    ];
}

/// Every byte that `STRING_LITERAL_QUOTE` does not take as itself.
pub(crate) struct StringStop;

impl ByteSet for StringStop {
    const MEMBERS: &'static [RangeInclusive<u8>] = &[b'\n'..=b'\n', b'\r'..=b'\r', b'"'..=b'"', b'\\'..=b'\\'];
}

/// The bytes of `EOL`.
pub(crate) struct LineBreak;

impl ByteSet for LineBreak {
    const MEMBERS: &'static [RangeInclusive<u8>] = &[b'\n'..=b'\n', b'\r'..=b'\r'];
}

/// Every byte that begins a character with an escape in canonical N-Quads. `0xEF` is the lead byte of U+F000 to U+FFFF.
pub(crate) struct EscapeCandidate;

impl ByteSet for EscapeCandidate {
    const MEMBERS: &'static [RangeInclusive<u8>] = &[0x00..=0x1F, b'"'..=b'"', b'\\'..=b'\\', 0x7F..=0x7F, 0xEF..=0xEF];
}

/// The index of the first byte that an `IRIREF` does not take as itself (RDF 1.1 N-Triples section 7).
///
/// That is the closing `>`, the backslash of a `UCHAR` escape, or a byte that an `IRIREF` cannot hold there, which is a
/// control character, a space or one of ``< " { } | ^ ` ``. Bytes beyond ASCII are passed.
///
/// # Examples
///
/// Read the IRI that follows an opening `<`.
///
/// ```
/// use lekton_scan::find_iri_stop;
///
/// let rest = b"http://example.com/s> <http://example.com/p> \"o\" .";
/// let stop = find_iri_stop(rest);
/// assert_eq!(stop, Some(20));
/// assert_eq!(stop.and_then(|at| rest.get(at)), Some(&b'>'));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[inline]
#[must_use]
pub fn find_iri_stop(bytes: &[u8]) -> Option<usize> {
    kernel::find::<IriStop>(bytes)
}

/// The index of the first byte that a `STRING_LITERAL_QUOTE` does not take as itself (RDF 1.1 N-Triples section 7).
///
/// That is the closing `"`, the backslash of an escape, or a line feed or carriage return, which a string cannot hold.
///
/// # Examples
///
/// Read the text up to the first escape of a string.
///
/// ```
/// use lekton_scan::find_string_stop;
///
/// let rest = br#"Lekton\tan "expression" .""#;
/// assert_eq!(find_string_stop(rest), Some(6));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[inline]
#[must_use]
pub fn find_string_stop(bytes: &[u8]) -> Option<usize> {
    kernel::find::<StringStop>(bytes)
}

/// The index of the first line feed or carriage return, the bytes of `EOL` (RDF 1.1 N-Triples section 7).
///
/// # Examples
///
/// Skip a comment.
///
/// ```
/// use lekton_scan::find_line_break;
///
/// let document =
///     b"# a comment\n<http://example.com/s> <http://example.com/p> <http://example.com/o> .\n";
/// assert_eq!(find_line_break(document), Some(11));
/// assert_eq!(find_line_break(b"# the last line"), None);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[inline]
#[must_use]
pub fn find_line_break(bytes: &[u8]) -> Option<usize> {
    kernel::find::<LineBreak>(bytes)
}

/// The index of the first byte of `text` that begins a character which canonical N-Quads may escape in a literal
/// (RDF Dataset Canonicalization appendix A).
///
/// That is a control character, `"`, `\`, U+007F, or `0xEF`. The byte `0xEF` begins every character from U+F000 to
/// U+FFFF, of which U+FFFE and U+FFFF are escaped, so the caller decodes that character to decide. All other bytes that
/// the function stops at begin an escape.
///
/// # Examples
///
/// Copy the text before the first escape in one piece.
///
/// ```
/// use lekton_scan::find_escape_candidate;
///
/// assert_eq!(
///     find_escape_candidate("nothing to escape, žiadna zmena"),
///     None
/// );
/// assert_eq!(find_escape_candidate("one\ttab"), Some(3));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[inline]
#[must_use]
pub fn find_escape_candidate(text: &str) -> Option<usize> {
    kernel::find::<EscapeCandidate>(text.as_bytes())
}

#[cfg(test)]
mod tests;
