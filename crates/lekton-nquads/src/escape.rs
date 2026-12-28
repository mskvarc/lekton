//! The escape sequences `UCHAR` and `ECHAR` (RDF 1.1 N-Triples section 7).

use crate::{
    cursor::Cursor,
    enclosed::Enclosed,
    error::{Fault, defect::Defect},
};

/// Reads the escape sequence that comes next, backslash included, and gives the character it stands for.
///
/// An IRI allows only the numeric escapes.
pub(crate) fn read_escape(cursor: &mut Cursor<'_>, within: Enclosed) -> Result<char, Fault> {
    let start = cursor.position();
    cursor.pass('\\');
    let letter = cursor.rest().chars().next().filter(|letter| !matches!(letter, '\n' | '\r'));
    if let Some(letter) = letter {
        cursor.pass(letter);
    }
    match (letter, within) {
        (Some('u'), _) => read_code_point(cursor, start, 4, within),
        (Some('U'), _) => read_code_point(cursor, start, 8, within),
        (Some('t'), Enclosed::Literal) => Ok('\t'),
        (Some('b'), Enclosed::Literal) => Ok('\u{8}'),
        (Some('n'), Enclosed::Literal) => Ok('\n'),
        (Some('r'), Enclosed::Literal) => Ok('\r'),
        (Some('f'), Enclosed::Literal) => Ok('\u{C}'),
        (Some(quoted @ ('"' | '\'' | '\\')), Enclosed::Literal) => Ok(quoted),
        (Some(_) | None, Enclosed::Iri | Enclosed::Literal) => Err(Fault::new(Defect::Escape(within), cursor.since(start))),
    }
}

/// Reads the digits of a numeric escape that began at `start`.
fn read_code_point(cursor: &mut Cursor<'_>, start: usize, digits: usize, within: Enclosed) -> Result<char, Fault> {
    let hexadecimal = cursor.rest().bytes().map_while(|byte| char::from(byte).to_digit(16));
    // Eight digits of four bits fill a `u32`.
    let (length, code_point) = hexadecimal
        .take(digits)
        .fold((0, 0), |(length, number), digit| (length + 1, number << 4 | digit));
    cursor.take(length);
    if length < digits {
        return Err(Fault::new(Defect::Escape(within), cursor.since(start)));
    }
    char::from_u32(code_point).ok_or_else(|| Fault::new(Defect::NoCharacter, cursor.since(start)))
}

#[cfg(test)]
mod tests;
