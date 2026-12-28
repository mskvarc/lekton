//! The mapping between the blank nodes of two isomorphic datasets.

use crate::{TermId, iter::BijectionPairs};
use alloc::vec::Vec;
use core::fmt;

/// Which blank node of one dataset is which blank node of another.
///
/// [`iso::bijection`](crate::iso::bijection) returns it. Every blank node that a quad of its `from` dataset uses has
/// exactly one partner in its `to` dataset, and replacing each node by its partner turns `from` into `to`.
///
/// ```
/// use lekton_rdf::{Document, iso};
///
/// fn print_partners(from: &Document, to: &Document) -> anyhow::Result<()> {
///     let Some(bijection) = iso::bijection(from, to)? else {
///         println!("the documents differ");
///         return Ok(());
///     };
///     for (blank, partner) in &bijection {
///         println!("{} is {}", blank.display(from), partner.display(to));
///     }
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct Bijection {
    /// Each node with its partner, in the order of the nodes.
    pairs: Vec<(TermId, TermId)>,
}

impl Bijection {
    /// The mapping of these pairs, repeats allowed. No node of either dataset has two partners.
    pub(super) fn new(mut pairs: Vec<(TermId, TermId)>) -> Bijection {
        pairs.sort_unstable();
        pairs.dedup();
        Bijection { pairs }
    }

    /// The partner in `to` of a blank node of `from`, or `None` if `from` does not use the node. It takes ids of `from` only.
    ///
    /// ```
    /// use lekton_rdf::{TermId, iso::Bijection};
    ///
    /// fn rename(bijection: &Bijection, term: TermId) -> TermId {
    ///     bijection.get(term).unwrap_or(term)
    /// }
    /// ```
    #[must_use]
    pub fn get(&self, blank: TermId) -> Option<TermId> {
        let place = self.pairs.binary_search_by_key(&blank, |(blank, _)| *blank).ok()?;
        self.pairs.get(place).map(|(_, partner)| *partner)
    }

    /// Each blank node of `from` with its partner in `to`, in no specified order. `for pair in &bijection` does the same.
    ///
    /// ```
    /// use lekton_rdf::{TermId, iso::Bijection};
    ///
    /// fn partners(bijection: &Bijection) -> Vec<TermId> {
    ///     bijection.iter().map(|(_, partner)| partner).collect()
    /// }
    /// ```
    #[must_use]
    pub fn iter(&self) -> BijectionPairs<'_> {
        BijectionPairs::new(self.pairs.iter())
    }

    /// The number of pairs, which is the number of blank nodes that each dataset uses.
    ///
    /// ```
    /// use lekton_rdf::{Document, iso};
    ///
    /// let bijection = iso::bijection(&Document::new(), &Document::new())?;
    /// assert_eq!(bijection.map(|pairs| pairs.len()), Some(0));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    /// Whether the datasets use no blank nodes.
    ///
    /// ```
    /// use lekton_rdf::{Document, iso};
    ///
    /// let bijection = iso::bijection(&Document::new(), &Document::new())?;
    /// assert!(bijection.is_some_and(|pairs| pairs.is_empty()));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}

// A derive would print every pair.
/// Shows the number of pairs.
impl fmt::Debug for Bijection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bijection").field("pairs", &self.len()).finish_non_exhaustive()
    }
}

impl<'a> IntoIterator for &'a Bijection {
    type Item = (TermId, TermId);
    type IntoIter = BijectionPairs<'a>;

    fn into_iter(self) -> BijectionPairs<'a> {
        self.iter()
    }
}
