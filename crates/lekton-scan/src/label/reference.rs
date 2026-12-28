//! `BLANK_NODE_LABEL` read plainly from its production, one character at a time, for the tests and the fuzz targets.

/// `PN_CHARS_BASE`, by code points.
const PN_CHARS_BASE: [(u32, u32); 14] = [
    (0x41, 0x5A),
    (0x61, 0x7A),
    (0xC0, 0xD6),
    (0xD8, 0xF6),
    (0xF8, 0x2FF),
    (0x370, 0x37D),
    (0x37F, 0x1FFF),
    (0x200C, 0x200D),
    (0x2070, 0x218F),
    (0x2C00, 0x2FEF),
    (0x3001, 0xD7FF),
    (0xF900, 0xFDCF),
    (0xFDF0, 0xFFFD),
    (0x1_0000, 0xE_FFFF),
];

/// `[0-9]`, and what `PN_CHARS_U` adds to `PN_CHARS_BASE` without the colon.
const FIRST: [(u32, u32); 2] = [(0x30, 0x39), (0x5F, 0x5F)];

/// What `PN_CHARS` adds to `PN_CHARS_U` and `[0-9]`.
const LATER: [(u32, u32); 4] = [(0x2D, 0x2D), (0xB7, 0xB7), (0x300, 0x36F), (0x203F, 0x2040)];

/// Whether one of `ranges` holds `character`.
fn holds(ranges: &[(u32, u32)], character: char) -> bool {
    ranges.iter().any(|&(first, last)| (first..=last).contains(&u32::from(character)))
}

/// Whether a label can begin with `character`.
pub(crate) fn begins(character: char) -> bool {
    holds(&PN_CHARS_BASE, character) || holds(&FIRST, character)
}

/// Whether a label can end with `character`.
pub(crate) fn ends(character: char) -> bool {
    begins(character) || holds(&LATER, character)
}

/// The index of the byte after the label at the start of `text`.
pub(crate) fn end(text: &str) -> Option<usize> {
    let mut end = None;
    for (at, character) in text.char_indices() {
        let accepted = if at == 0 { begins(character) } else { ends(character) };
        if accepted {
            end = Some(at + character.len_utf8());
        } else if at == 0 || character != '.' {
            break;
        }
    }
    end
}
