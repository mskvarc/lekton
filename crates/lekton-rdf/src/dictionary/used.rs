//! Which terms of a dictionary are in use.

use crate::{
    Dictionary,
    TermId,
    dictionary::{literals::Reading, marks::Marks},
};
use alloc::vec::Vec;

/// How many terms of a dictionary are passed over in the time that sorting one id takes.
const PASS_COST: usize = 16;

/// Terms of a dictionary to take over, each once and in the order of their ids. The built-in IRIs are not among them, because
/// they have the same id everywhere.
pub(super) struct UsedTerms(Vec<TermId>);

impl UsedTerms {
    /// The terms of `live` that `dictionary` has, and the datatypes of the literals among them.
    ///
    /// A few terms are found without going through the whole dictionary, so taking small parts out of a large one stays fast.
    pub(super) fn new(dictionary: &Dictionary, live: impl IntoIterator<Item = TermId>) -> UsedTerms {
        let mut live = live.into_iter();
        let mut few = Vec::new();
        for id in live.by_ref() {
            few.push(id);
            if !dictionary.is_small_part(few.len()) {
                return UsedTerms(Marks::new(dictionary, few.into_iter().chain(live)).into_ids());
            }
        }
        let datatypes: Vec<TermId> = few.iter().filter_map(|id| dictionary.datatype(*id)).collect();
        few.extend(datatypes);
        few.retain(|id| !id.is_built_in() && dictionary.has(*id));
        few.sort_unstable();
        few.dedup();
        UsedTerms(few)
    }

    /// The number of terms.
    pub(super) const fn len(&self) -> usize {
        self.0.len()
    }

    /// The terms in the order of their ids, which has the IRIs before the literals.
    pub(super) fn iter(&self) -> impl Iterator<Item = TermId> {
        self.0.iter().copied()
    }
}

impl Dictionary {
    /// Whether handling `count` terms one by one costs less than going through all terms once.
    pub(super) fn is_small_part(&self, count: usize) -> bool {
        count.saturating_mul(PASS_COST) < self.len()
    }

    /// The datatype of a literal, or `None` for one with a language tag and for any other term.
    pub(super) fn datatype(&self, id: TermId) -> Option<TermId> {
        let number = id.is_literal().then(|| self.numbering.number(id))??;
        match self.literals.literal(number)?.1 {
            Reading::Datatype(datatype) => Some(datatype),
            Reading::Language(_) => None,
        }
    }
}

#[cfg(test)]
mod tests;
