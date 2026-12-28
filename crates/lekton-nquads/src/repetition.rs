//! Terms that a statement shares with the one before it.

use crate::{cursor::Cursor, error::Fault};
use lekton_rdf::TermId;

/// The terms of the last statement in the positions where the next one often has the same.
///
/// Statements about one subject, or in one graph, usually follow each other. Comparing with the text from before takes less
/// time than checking a term and looking it up. The terms belong to one dictionary and one scope of blank nodes.
#[derive(Default)]
pub(crate) struct LastTerms<'a> {
    /// The subject.
    pub(crate) subject: LastTerm<'a>,
    /// The predicate.
    pub(crate) predicate: LastTerm<'a>,
    /// The graph name.
    pub(crate) graph: LastTerm<'a>,
}

/// The term that was read last in one position, as its text and its id, or `None` if there was none that can be recognised by
/// its text.
#[derive(Default)]
pub(crate) struct LastTerm<'a>(Option<(&'a str, TermId)>);

impl<'a> LastTerm<'a> {
    /// Takes the term from before if the same text comes next, and lets `read` read the term otherwise.
    pub(crate) fn or_read(&mut self, cursor: &mut Cursor<'a>, read: impl FnOnce(&mut Cursor<'a>) -> Result<TermId, Fault>) -> Result<TermId, Fault> {
        if let Some((text, id)) = self.0
            && cursor.pass_text(text)
        {
            cursor.skip_blanks();
            return Ok(id);
        }
        let mut before = *cursor;
        let id = read(cursor)?;
        let text = before.take(cursor.position() - before.position());
        // The same text is a whole term wherever it stands only if it shows its end, which is a `>` or the blanks after it.
        self.0 = text.filter(|text| id.is_iri() || text.ends_with([' ', '\t'])).map(|text| (text, id));
        Ok(id)
    }
}

#[cfg(test)]
mod tests;
