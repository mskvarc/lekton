//! The iterator over the pairs of a bijection.

use crate::TermId;
use core::{fmt, iter::FusedIterator, slice};

/// The blank nodes of one dataset, each with its partner in the other. [`Bijection::iter`](crate::iso::Bijection::iter) returns it.
///
/// ```
/// use lekton_rdf::{Document, iso};
///
/// let (from, to) = (Document::new(), Document::new());
/// if let Some(bijection) = iso::bijection(&from, &to)? {
///     for (blank, partner) in &bijection {
///         println!("{blank:?} is {partner:?}");
///     }
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct BijectionPairs<'a> {
    /// The pairs that are left.
    left: slice::Iter<'a, (TermId, TermId)>,
}

impl<'a> BijectionPairs<'a> {
    /// The pairs of a bijection.
    pub(crate) const fn new(left: slice::Iter<'a, (TermId, TermId)>) -> BijectionPairs<'a> {
        BijectionPairs { left }
    }
}

/// Shows how many pairs are left.
impl fmt::Debug for BijectionPairs<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BijectionPairs").field("left", &self.left.len()).finish_non_exhaustive()
    }
}

impl Iterator for BijectionPairs<'_> {
    type Item = (TermId, TermId);

    fn next(&mut self) -> Option<(TermId, TermId)> {
        self.left.next().copied()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.left.size_hint()
    }
}

impl ExactSizeIterator for BijectionPairs<'_> {}

impl FusedIterator for BijectionPairs<'_> {}
