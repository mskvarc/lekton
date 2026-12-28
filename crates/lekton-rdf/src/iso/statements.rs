//! The statements of two datasets, and those of them that need no search.

use crate::{DatasetView, Dictionary, Quad, TermId, TermRef, iso::sides::Sides, term::LiteralRef};
use alloc::vec::Vec;
use core::ptr;
use hashbrown::HashTable;

/// The statements of each dataset that hold a blank node, or `None` if the others already differ.
///
/// The IRIs and the literals of the second dataset get the ids of the first dictionary. Its blank nodes keep their own.
pub(super) fn about_blank_nodes(first: DatasetView<'_>, second: DatasetView<'_>) -> Option<Sides<Vec<Quad>>> {
    if first.dataset().len() != second.dataset().len() {
        return None;
    }
    let mut statements = Sides {
        first: first.dataset().iter().filter(has_blank).collect::<Vec<Quad>>(),
        second: Vec::new(),
    };
    let mut translation = Translation::new(second.dictionary(), first.dictionary());
    for quad in second.dataset() {
        // A term that the first dictionary lacks is in no statement of the first dataset.
        let quad = quad.replace_terms(|term| translation.term(term)).ok()?;
        if has_blank(&quad) {
            statements.second.push(quad);
        } else if !first.dataset().contains(quad) {
            return None;
        }
    }
    // The datasets are equally large, so every other statement of the first one was met too.
    if statements.first.len() != statements.second.len() {
        return None;
    }
    Some(statements)
}

/// Whether a term of the statement is a blank node.
fn has_blank(quad: &Quad) -> bool {
    quad.terms().any(TermId::is_blank)
}

/// Finds the terms of one dictionary in another. Different terms have different ids there too.
struct Translation<'a> {
    /// The dictionaries, or `None` if they are one and the same.
    dictionaries: Option<(&'a Dictionary, &'a Dictionary)>,
    /// The terms that were looked up, each with its id in the other dictionary. A long text that many statements share is
    /// read only once.
    known: HashTable<(TermId, TermId)>,
}

impl<'a> Translation<'a> {
    /// From ids of the first dictionary to ids of the second one.
    fn new(from: &'a Dictionary, to: &'a Dictionary) -> Translation<'a> {
        Translation {
            dictionaries: (!ptr::eq(from, to)).then_some((from, to)),
            known: HashTable::new(),
        }
    }

    /// The id of an equal term, or `None` if there is none. A blank node keeps its id.
    fn term(&mut self, term: TermId) -> Option<TermId> {
        let Some((from, to)) = self.dictionaries else {
            return Some(term);
        };
        if term.is_blank() {
            return Some(term);
        }
        if let Some(found) = self.known(term) {
            return Some(found);
        }
        let found = match from.resolve(term)? {
            TermRef::Iri(iri) => to.get_iri(iri.as_str())?,
            TermRef::Blank(_) => term,
            TermRef::Literal(literal) => match literal.language() {
                Some(language) => to.get_lang_literal(literal.lexical(), language)?,
                None => to.get_literal(literal.lexical(), self.datatype(literal)?)?,
            },
        };
        self.keep(term, found);
        Some(found)
    }

    /// The id of the datatype of a literal in the other dictionary. Many literals can share a long one.
    fn datatype(&mut self, literal: LiteralRef<'_>) -> Option<TermId> {
        let datatype = literal.datatype();
        if let Some(found) = self.known(datatype) {
            return Some(found);
        }
        let (_, to) = self.dictionaries?;
        let found = to.get_iri(literal.datatype_iri().as_str())?;
        self.keep(datatype, found);
        Some(found)
    }

    /// The id of a term that was looked up before.
    fn known(&self, term: TermId) -> Option<TermId> {
        self.known.find(hash(term), |(known, _)| *known == term).map(|(_, found)| *found)
    }

    /// Keeps the id of a term that was not looked up before.
    fn keep(&mut self, term: TermId, found: TermId) {
        self.known.insert_unique(hash(term), (term, found), |(known, _)| hash(*known));
    }
}

/// The hash of an id. Ids are numbers side by side, which a multiplication by an odd number spreads.
fn hash(term: TermId) -> u64 {
    let product = u64::from(term.to_bits()).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    product ^ (product >> 32)
}
