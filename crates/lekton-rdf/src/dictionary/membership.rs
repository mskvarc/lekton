//! Asking whether a dictionary has a term, and which one it is.

use crate::{
    Dictionary,
    Quad,
    TermError,
    TermId,
    TermKind,
    dictionary::{built_in, numbering::Numbering},
};

impl Dictionary {
    /// Which ids the terms of this dictionary have.
    pub(crate) const fn numbering(&self) -> Numbering {
        self.numbering
    }

    /// Whether an id names a term of this dictionary. No text is looked at, because every quad of a document is checked.
    pub(crate) fn has(&self, id: TermId) -> bool {
        match id.kind() {
            TermKind::Iri => match self.numbering.number(id) {
                Some(number) => (number as usize) < self.iris.len(),
                None => built_in::text(id.index()).is_some(),
            },
            TermKind::Blank => self.has_blank(id),
            TermKind::Literal => self.numbering.number(id).is_some_and(|number| (number as usize) < self.literals.len()),
        }
    }

    /// Refuses an id that names no term of this dictionary.
    pub(crate) fn check_term(&self, id: TermId) -> Result<(), TermError> {
        if self.has(id) { Ok(()) } else { Err(TermError::unknown(id)) }
    }

    /// Refuses a quad with a term that this dictionary does not have.
    pub(crate) fn check_quad(&self, quad: Quad) -> Result<(), TermError> {
        quad.terms().try_for_each(|term| self.check_term(term))
    }
}
