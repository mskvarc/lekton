//! The canonical labels of the blank nodes of a dataset.

use crate::ends::Ends;
use alloc::{string::String, vec::Vec};
use core::{
    fmt::{self, Write},
    iter::FusedIterator,
};
use lekton_rdf::TermId;

/// Which blank node has which canonical label.
#[derive(Clone, Debug)]
pub(crate) struct LabelTable {
    /// The nodes in the order in which they got their labels.
    issued: Vec<TermId>,
    /// The labels in the same order, without anything between them.
    text: String,
    /// Where each label ends in the text.
    ends: Ends,
    /// Each node with its place in that order, in the order of the ids.
    places: Vec<(TermId, usize)>,
}

impl LabelTable {
    /// Labels the nodes `c14n0`, `c14n1` and so on.
    pub(crate) fn new(issued: Vec<TermId>) -> Result<LabelTable, fmt::Error> {
        let mut text = String::new();
        let mut ends = Ends::with_capacity(issued.len());
        for number in 0..issued.len() {
            write!(text, "c14n{number}")?;
            ends.push(text.len());
        }
        let mut places: Vec<(TermId, usize)> = issued.iter().copied().zip(0..).collect();
        places.sort_unstable();
        Ok(LabelTable { issued, text, ends, places })
    }

    /// The number of nodes.
    pub(crate) const fn len(&self) -> usize {
        self.issued.len()
    }

    /// The label of a node.
    pub(crate) fn get(&self, blank: TermId) -> Option<&str> {
        let found = self.places.binary_search_by_key(&blank, |(node, _)| *node).ok()?;
        let (_, place) = self.places.get(found)?;
        self.at(*place)
    }

    /// Every node with its label.
    pub(crate) const fn iter(&self) -> Labels<'_> {
        Labels { table: self, next: 0 }
    }

    /// The label at a place.
    fn at(&self, place: usize) -> Option<&str> {
        self.text.get(self.ends.range(place)?)
    }
}

/// The blank nodes of a dataset with their canonical labels, which have no leading `_:`.
/// [`Canonical::labels`](crate::Canonical::labels) returns it.
///
/// ```
/// let document = lekton_nquads::parse("_:alice <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
/// let canonical = lekton_canon::canonicalize(&document)?;
/// assert_eq!(
///     canonical.labels().map(|(_, label)| label).next(),
///     Some("c14n0")
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct Labels<'a> {
    /// The labels.
    table: &'a LabelTable,
    /// The place of the next one.
    next: usize,
}

/// Shows how many labels are left.
impl fmt::Debug for Labels<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Labels").field("left", &self.left()).finish_non_exhaustive()
    }
}

impl Labels<'_> {
    /// How many labels are left.
    const fn left(&self) -> usize {
        self.table.len().saturating_sub(self.next)
    }
}

impl<'a> Iterator for Labels<'a> {
    type Item = (TermId, &'a str);

    fn next(&mut self) -> Option<(TermId, &'a str)> {
        let node = *self.table.issued.get(self.next)?;
        let label = self.table.at(self.next)?;
        self.next += 1;
        Some((node, label))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left(), Some(self.left()))
    }
}

impl ExactSizeIterator for Labels<'_> {}

impl FusedIterator for Labels<'_> {}
