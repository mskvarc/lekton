//! The iterator over the labels of a scope.

use crate::{TermId, dictionary::arena::Texts};
use core::{fmt, iter::FusedIterator, slice};

/// The blank nodes of a scope with their labels, which have no leading `_:`. [`BlankScope::iter`](crate::BlankScope::iter)
/// returns it.
///
/// ```
/// use lekton_rdf::Document;
///
/// let mut document = Document::new();
/// let alice = document.blank("alice")?;
/// let labels: Vec<_> = document.blank_scope().iter().collect();
/// assert_eq!(labels, [(alice, "alice")]);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct BlankLabels<'a> {
    /// The nodes that are left.
    nodes: slice::Iter<'a, TermId>,
    /// The label of each of them.
    labels: Texts<'a>,
}

impl<'a> BlankLabels<'a> {
    /// Pairs each node with the label at the same place.
    pub(crate) const fn new(nodes: slice::Iter<'a, TermId>, labels: Texts<'a>) -> BlankLabels<'a> {
        BlankLabels { nodes, labels }
    }
}

/// Shows how many labels are left.
impl fmt::Debug for BlankLabels<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlankLabels").field("left", &self.nodes.len()).finish_non_exhaustive()
    }
}

impl<'a> Iterator for BlankLabels<'a> {
    type Item = (TermId, &'a str);

    fn next(&mut self) -> Option<(TermId, &'a str)> {
        Some((*self.nodes.next()?, self.labels.next()?))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.nodes.size_hint()
    }
}

impl ExactSizeIterator for BlankLabels<'_> {}

impl FusedIterator for BlankLabels<'_> {}
