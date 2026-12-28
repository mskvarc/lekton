//! Texts between two delimiters, which are the IRIs and the lexical forms.

use crate::{
    cursor::Cursor,
    error::{Fault, defect::Defect},
    escape::read_escape,
};
use alloc::{borrow::Cow, string::String};
use lekton_scan::{find_iri_stop, find_string_stop};

/// The bytes that a short text with an escape gets for what follows, so that most texts are not moved while they grow.
const ROOM_AFTER_ESCAPE: usize = 64;

/// The most bytes that the length of the text before the first escape adds to [`ROOM_AFTER_ESCAPE`].
const MOST_ADDED_ROOM: usize = 1 << 16;

/// A token that encloses a text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Enclosed {
    /// `IRIREF`, an IRI between `<` and `>`.
    Iri,
    /// `STRING_LITERAL_QUOTE`, a lexical form between two `"`.
    Literal,
}

impl Enclosed {
    /// The delimiter at the end.
    pub(crate) const fn closing(self) -> char {
        match self {
            Enclosed::Iri => '>',
            Enclosed::Literal => '"',
        }
    }

    /// Reads the token, whose opening delimiter comes next, and gives the text it stands for.
    pub(crate) fn read<'a>(self, cursor: &mut Cursor<'a>) -> Result<Cow<'a, str>, Fault> {
        let start = cursor.position();
        cursor.take(1);
        let plain = self.read_plain(cursor, start)?;
        if cursor.pass(self.closing()) {
            return Ok(Cow::Borrowed(plain));
        }
        let room = plain.len().min(MOST_ADDED_ROOM) + ROOM_AFTER_ESCAPE;
        let mut text = String::with_capacity(plain.len() + room.min(cursor.rest().len()));
        text.push_str(plain);
        while !cursor.pass(self.closing()) {
            let escaped = read_escape(cursor, self)?;
            let plain = self.read_plain(cursor, start)?;
            make_room(&mut text, escaped.len_utf8() + plain.len(), cursor.rest().len());
            text.push(escaped);
            text.push_str(plain);
        }
        Ok(Cow::Owned(text))
    }

    /// Reads what stands for itself. The closing delimiter or a backslash comes after it.
    fn read_plain<'a>(self, cursor: &mut Cursor<'a>, start: usize) -> Result<&'a str, Fault> {
        let rest = cursor.rest();
        let stop = match self {
            Enclosed::Iri => find_iri_stop(rest.as_bytes()),
            Enclosed::Literal => find_string_stop(rest.as_bytes()),
        };
        let plain = cursor.take(stop.unwrap_or(rest.len()));
        match cursor.rest().chars().next() {
            Some(next) if next == '\\' || next == self.closing() => plain.ok_or_else(|| self.unterminated(cursor, start)),
            None | Some('\n' | '\r') => Err(self.unterminated(cursor, start)),
            Some(other) => {
                let start = cursor.position();
                Err(Fault::new(Defect::IriCharacter(other), start..start + other.len_utf8()))
            }
        }
    }

    /// The fault of a token that began at `start` and has no end on its line.
    const fn unterminated(self, cursor: &Cursor<'_>, start: usize) -> Fault {
        Fault::new(Defect::Unterminated(self), cursor.since(start))
    }
}

/// Makes room for `added` more bytes of a text whose source has `left` bytes after them.
///
/// A `String` that grows by itself doubles, and panics if that is more than `isize::MAX` bytes. No escape is shorter than
/// what it stands for, so a text that gets at most `left` bytes on top is never longer than its source, which fits.
fn make_room(text: &mut String, added: usize, left: usize) {
    if text.capacity() - text.len() < added {
        text.reserve_exact(added + text.len().min(left));
    }
}

#[cfg(test)]
mod tests;
