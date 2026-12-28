//! Copying terms from another dictionary, which has checked them.

use crate::{
    Dictionary,
    Remap,
    TermError,
    TermId,
    TermKind,
    dictionary::{limit::Full, literals::Reading, used::UsedTerms},
};

impl Dictionary {
    /// Adds some terms of `other`, its blank nodes as new ones, and gives the new id of each.
    ///
    /// # Errors
    ///
    /// There is no room for one of the terms, or `other` does not have it. The terms before it stay.
    pub(super) fn copy_used(&mut self, other: &Dictionary, used: &UsedTerms) -> Result<Remap, TermError> {
        let mut ids = Remap::of_part(other, used.len());
        for old in used.iter() {
            // The IRIs come first, so the datatype of a literal has moved before the literal does.
            let new = self.copy_term(other, old, &ids)?.ok_or_else(|| TermError::unknown(old))?;
            ids.add(old, new);
        }
        Ok(ids)
    }

    /// The id here of a term of `other`, or `None` if `other` does not have it.
    fn copy_term(&mut self, other: &Dictionary, old: TermId, ids: &Remap) -> Result<Option<TermId>, TermError> {
        let Some(number) = other.numbering.number(old) else {
            return Ok(None);
        };
        let new = match old.kind() {
            TermKind::Iri => other.iris.text(number).map(|iri| self.copy_iri(iri)).transpose(),
            TermKind::Blank => return self.fresh_blank().map(Some),
            TermKind::Literal => match other.literals.literal(number) {
                Some((lexical, reading)) => self.copy_literal(other, lexical, reading, ids),
                None => Ok(None),
            },
        };
        new.map_err(Full::error)
    }

    /// The id here of an IRI that is not built in.
    pub(super) fn copy_iri(&mut self, iri: &str) -> Result<TermId, Full> {
        let index = self.iris.intern(&self.hashing, iri, self.limit)?;
        self.numbering.id(TermKind::Iri, index).ok_or(Full)
    }

    /// The id here of a literal of `other`, or `None` if its datatype did not move. `ids` holds the ids here of the IRIs.
    pub(super) fn copy_literal(&mut self, other: &Dictionary, lexical: &str, reading: Reading, ids: &Remap) -> Result<Option<TermId>, Full> {
        let reading = match reading {
            Reading::Datatype(datatype) => ids.term(datatype).map(Reading::Datatype),
            Reading::Language(index) => {
                let copy = other.languages.text(index).map(|tag| self.languages.intern(&self.hashing, tag, self.limit));
                copy.transpose()?.map(Reading::Language)
            }
        };
        let Some(reading) = reading else { return Ok(None) };
        let index = self.literals.intern(&self.hashing, lexical, reading, self.limit)?;
        self.numbering.id(TermKind::Literal, index).map(Some).ok_or(Full)
    }
}
