//! The rule for blank node labels.

use crate::{byte_set::ByteSet, kernel};
use core::ops::RangeInclusive;

#[cfg(any(test, lekton_fuzzing))]
pub(crate) mod reference;

/// Every byte that ends a run of the ASCII characters of a label, which are the ASCII part of `PN_CHARS` and the dot.
pub(crate) struct LabelStop;

impl ByteSet for LabelStop {
    const MEMBERS: &'static [RangeInclusive<u8>] = &[0x00..=b',', b'/'..=b'/', b':'..=b'@', b'['..=b'^', b'`'..=b'`', b'{'..=0xFF];
}

/// The index of the byte after the longest blank node label at the start of `text`, or `None` where no label begins there. The
/// whole text is a label if the index is its length.
///
/// A label is the part of `BLANK_NODE_LABEL` after `_:` (RDF 1.1 N-Triples section 7). It begins with a character of
/// `PN_CHARS_BASE`, a digit or `_`. A `-`, U+00B7, a combining character from U+0300 to U+036F, U+203F or U+2040 can follow, and
/// a `.` can stand anywhere but at the start and the end.
///
/// A `:` is not part of a label. The `PN_CHARS_U` of N-Triples and N-Quads lists it, which entry 30 of the RDF 1.1 errata
/// aligns with Turtle.
///
/// # Examples
///
/// The dot that ends a statement is not part of the label before it.
///
/// ```
/// use lekton_scan::find_blank_node_label_end;
///
/// let rest = "b0.1.";
/// let end = find_blank_node_label_end(rest);
/// assert_eq!(end, Some(4));
/// assert_eq!(end.and_then(|end| rest.get(..end)), Some("b0.1"));
/// assert_eq!(find_blank_node_label_end("b:0"), Some(1));
/// assert_eq!(find_blank_node_label_end(" b0"), None);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[must_use]
pub fn find_blank_node_label_end(text: &str) -> Option<usize> {
    let first = text.chars().next()?;
    if !begins_label(first) {
        return None;
    }
    let mut end = first.len_utf8();
    loop {
        let rest = text.get(end..)?;
        let stop = kernel::find::<LabelStop>(rest.as_bytes()).unwrap_or(rest.len());
        end += stop;
        match rest.get(stop..)?.chars().next() {
            Some(next) if !next.is_ascii() && continues_label(next) => end += next.len_utf8(),
            Some(_) | None => break,
        }
    }
    // The first character is not a dot, so the label keeps at least that one.
    let mut label = text.as_bytes().get(..end)?;
    while let [shorter @ .., b'.'] = label {
        label = shorter;
    }
    Some(label.len())
}

/// Whether `character` is `PN_CHARS_U` or a digit.
const fn begins_label(character: char) -> bool {
    matches!(
        character,
        'A'..='Z'
            | 'a'..='z'
            | '0'..='9'
            | '_'
            | '\u{C0}'..='\u{D6}'
            | '\u{D8}'..='\u{F6}'
            | '\u{F8}'..='\u{2FF}'
            | '\u{370}'..='\u{37D}'
            | '\u{37F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}'
            | '\u{2070}'..='\u{218F}'
            | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}'
            | '\u{F900}'..='\u{FDCF}'
            | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}'
    )
}

/// Whether `character` is `PN_CHARS`.
const fn continues_label(character: char) -> bool {
    begins_label(character) || matches!(character, '-' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}

#[cfg(test)]
mod tests;
