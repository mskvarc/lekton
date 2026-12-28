//! The iterator over the terms that stand in one position, each once.

use crate::{Position, Quad, TermId, iter::Scan};
use alloc::vec::{self, Vec};
use core::{
    fmt,
    iter::{self, FusedIterator},
};

/// The terms that stand in one position of the quads that match a pattern, each once. [`Dataset::subjects`](crate::Dataset::subjects),
/// [`Dataset::predicates`](crate::Dataset::predicates) and [`Dataset::objects`](crate::Dataset::objects) return it.
///
/// ```
/// use lekton_rdf::{Dataset, Pattern};
///
/// let dataset = Dataset::new();
/// assert_eq!(dataset.subjects(Pattern::ANY).next(), None);
/// ```
#[derive(Clone)]
pub struct Terms<'a> {
    /// The rows that are left to read, if they hold equal terms side by side.
    groups: Option<Groups<'a>>,
    /// The terms that were collected, which are all that is left if there are no groups.
    listed: vec::IntoIter<TermId>,
}

/// Rows that hold equal terms side by side.
#[derive(Clone)]
struct Groups<'a> {
    /// The quads that are left.
    quads: Scan<'a>,
    /// The position of the terms.
    position: Position,
    /// The number of parts of a row up to that position, itself included.
    depth: usize,
}

impl<'a> Terms<'a> {
    /// The terms at `position`, which the first `depth` parts of a row decide.
    pub(crate) fn grouped(quads: Scan<'a>, position: Position, depth: usize) -> Terms<'a> {
        Terms {
            groups: Some(Groups { quads, position, depth }),
            listed: vec::IntoIter::default(),
        }
    }

    /// The terms at `position` of quads in any order.
    pub(crate) fn listed(quads: impl Iterator<Item = Quad>, position: Position) -> Terms<'a> {
        let mut terms = Collection::new();
        terms.extend(quads.filter_map(|quad| quad.term(position)));
        Terms {
            groups: None,
            listed: terms.finish(),
        }
    }
}

/// How many terms are collected at least before repeated ones are removed.
const LEAST_COLLECTED: usize = 1024;

/// Collects terms. The memory follows the number of different terms and not the number of terms.
struct Collection {
    /// The terms so far, some of them more than once.
    terms: Vec<TermId>,
    /// The number of terms from which on repeated ones are removed.
    limit: usize,
}

impl Collection {
    /// No terms.
    const fn new() -> Collection {
        Collection {
            terms: Vec::new(),
            limit: LEAST_COLLECTED,
        }
    }

    /// Sorts the terms and removes repeated ones.
    fn tidy(&mut self) {
        self.terms.sort_unstable();
        self.terms.dedup();
    }

    /// Every term in ascending order, each once.
    fn finish(mut self) -> vec::IntoIter<TermId> {
        self.tidy();
        self.terms.shrink_to_fit();
        self.terms.into_iter()
    }
}

impl Extend<TermId> for Collection {
    fn extend<I: IntoIterator<Item = TermId>>(&mut self, terms: I) {
        for term in terms {
            if self.terms.len() >= self.limit {
                self.tidy();
                // Twice as many keep the cost of all sorting together near that of sorting once.
                self.limit = LEAST_COLLECTED.max(2 * self.terms.len());
            }
            self.terms.push(term);
        }
    }
}

impl Iterator for Terms<'_> {
    type Item = TermId;

    fn next(&mut self) -> Option<TermId> {
        while let Some(Groups { quads, position, depth }) = &mut self.groups {
            let quad = quads.next()?;
            if quads.has_changed_order() {
                let rest = iter::once(quad).chain(quads);
                *self = Terms::listed(rest, *position);
                break;
            }
            quads.jump_over(quad, *depth);
            // The default graph has no name to give.
            if let Some(term) = quad.term(*position) {
                return Some(term);
            }
        }
        self.listed.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.groups.is_some() { (0, None) } else { self.listed.size_hint() }
    }
}

impl FusedIterator for Terms<'_> {}

/// Shows nothing of the terms.
impl fmt::Debug for Terms<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Terms").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
