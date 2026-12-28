//! New ids of terms, found by the old ones.

use crate::{Dictionary, TermId, TermKind, dictionary::numbering::Numbering};
use alloc::{vec, vec::Vec};

/// The new id of each term that moved.
#[derive(Clone)]
pub(super) enum Moved {
    /// A place for every term of the old dictionary, for a large part of it.
    ByNumber(ByNumber),
    /// Each old id with the new one, in the order of the old ids, for a part so small that it costs less than going through
    /// the old dictionary.
    Few(Vec<(TermId, TermId)>),
}

/// New ids by kind and old number. A term that did not move has `None`.
#[derive(Clone)]
pub(super) struct ByNumber {
    /// Which ids the terms had.
    old: Numbering,
    /// The IRIs that are not built in.
    iris: Vec<Option<TermId>>,
    /// The blank nodes. No two have the same new id.
    blanks: Vec<Option<TermId>>,
    /// The literals.
    literals: Vec<Option<TermId>>,
}

impl Moved {
    /// Room for the new ids of all terms of `old`, which can be added in any order.
    pub(super) fn of_all(old: &Dictionary) -> Moved {
        Moved::ByNumber(ByNumber {
            old: old.numbering,
            iris: vec![None; old.iris.len()],
            blanks: vec![None; old.blanks as usize],
            literals: vec![None; old.literals.len()],
        })
    }

    /// Room for the new ids of `count` terms of `old`, which have to be added in the order of their old ids.
    pub(super) fn of_part(old: &Dictionary, count: usize) -> Moved {
        if old.is_small_part(count) {
            Moved::Few(Vec::with_capacity(count))
        } else {
            Moved::of_all(old)
        }
    }

    /// Adds the new id of a term that the old dictionary has.
    pub(super) fn add(&mut self, old: TermId, new: TermId) {
        match self {
            Moved::ByNumber(ids) => {
                let place = ids.old.number(old).and_then(|number| ids.of_kind_mut(old.kind()).get_mut(number as usize));
                if let Some(place) = place {
                    *place = Some(new);
                }
            }
            Moved::Few(ids) => ids.push((old, new)),
        }
    }

    /// The new id of a term, or `None` if it did not move.
    pub(super) fn get(&self, old: TermId) -> Option<TermId> {
        match self {
            Moved::ByNumber(ids) => *ids.of_kind(old.kind()).get(ids.old.number(old)? as usize)?,
            Moved::Few(ids) => {
                let place = ids.binary_search_by_key(&old, |(old, _)| *old).ok()?;
                ids.get(place).map(|(_, new)| *new)
            }
        }
    }

    /// The number of terms that moved.
    pub(super) fn count(&self) -> usize {
        match self {
            Moved::ByNumber(ids) => [&ids.iris, &ids.blanks, &ids.literals].into_iter().flatten().flatten().count(),
            Moved::Few(ids) => ids.len(),
        }
    }
}

impl ByNumber {
    /// The new ids of one kind of term.
    const fn of_kind(&self, kind: TermKind) -> &Vec<Option<TermId>> {
        match kind {
            TermKind::Iri => &self.iris,
            TermKind::Blank => &self.blanks,
            TermKind::Literal => &self.literals,
        }
    }

    /// The new ids of one kind of term, to be changed.
    const fn of_kind_mut(&mut self, kind: TermKind) -> &mut Vec<Option<TermId>> {
        match kind {
            TermKind::Iri => &mut self.iris,
            TermKind::Blank => &mut self.blanks,
            TermKind::Literal => &mut self.literals,
        }
    }
}
