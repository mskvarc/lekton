//! The new ids of terms that moved to another dictionary.

use crate::{
    BlankScope,
    Dataset,
    Dictionary,
    Quad,
    TermError,
    TermId,
    dictionary::{
        limit::{Full, Limit},
        moved::Moved,
    },
};
use alloc::vec::Vec;
use core::fmt;

/// Which id each term has after it moved from one dictionary to another.
///
/// [`Dictionary::merge`](crate::Dictionary::merge), [`Dictionary::merge_part`](crate::Dictionary::merge_part),
/// [`Dictionary::compact`](crate::Dictionary::compact), [`Document::merge`](crate::Document::merge),
/// [`Document::extract`](crate::Document::extract) and [`Document::compact`](crate::Document::compact) return one. It takes
/// ids of the old dictionary and gives ids of the new one. The constants of [`vocab`](crate::vocab) keep their id.
///
/// ```
/// use lekton_rdf::Dictionary;
///
/// let mut old = Dictionary::new();
/// let alice = old.iri("http://example.com/alice")?;
/// let bob = old.iri("http://example.com/bob")?;
///
/// let (new, ids) = old.compact([bob])?;
/// assert_eq!(ids.term(bob), new.get_iri("http://example.com/bob"));
/// assert_eq!(ids.term(alice), None);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone)]
pub struct Remap {
    /// The new id of each term that moved and is not built in.
    moved: Moved,
}

impl Remap {
    /// Room for the new ids of all terms of `old`, which can be added in any order.
    pub(super) fn of_all(old: &Dictionary) -> Remap {
        Remap { moved: Moved::of_all(old) }
    }

    /// Room for the new ids of `count` terms of `old`, which have to be added in the order of their old ids.
    pub(super) fn of_part(old: &Dictionary, count: usize) -> Remap {
        Remap {
            moved: Moved::of_part(old, count),
        }
    }

    /// Adds the new id of a term of the old dictionary that is not built in.
    pub(super) fn add(&mut self, old: TermId, new: TermId) {
        self.moved.add(old, new);
    }

    /// The new id of a term, or `None` for a term that did not move.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, vocab};
    ///
    /// let (_, ids) = Dictionary::new().compact([])?;
    /// assert_eq!(ids.term(vocab::rdf::TYPE), Some(vocab::rdf::TYPE));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn term(&self, old: TermId) -> Option<TermId> {
        if old.is_built_in() { Some(old) } else { self.moved.get(old) }
    }

    /// The quad with the new ids, or `None` if one of its terms did not move. A [`Triple`](crate::Triple) gives a quad of the
    /// default graph.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Document, Remap};
    ///
    /// fn copy_into(target: &mut Dataset, source: &Document, ids: &Remap) {
    ///     target.extend(source.iter().filter_map(|quad| ids.quad(quad)));
    /// }
    /// ```
    #[must_use]
    pub fn quad(&self, old: impl Into<Quad>) -> Option<Quad> {
        old.into().replace_terms(|term| self.term(term)).ok()
    }

    /// Every quad with the new ids, or the error of the first term that did not move.
    pub(crate) fn quads(&self, old: impl IntoIterator<Item = Quad>) -> Result<Vec<Quad>, TermError> {
        let moved = |quad: Quad| quad.replace_terms(|term| self.term(term)).map_err(TermError::unknown);
        old.into_iter().map(moved).collect()
    }

    /// The dataset with the new ids and the same [`Indexes`](crate::Indexes).
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Document, TermError};
    ///
    /// fn adopt(dictionary: &mut Dictionary, document: &Document) -> Result<Dataset, TermError> {
    ///     let ids = dictionary.merge(document.dictionary())?;
    ///     ids.dataset(document.dataset())
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// A term of the dataset did not move ([`UnknownTerm`](crate::TermErrorKind::UnknownTerm)), because the old
    /// dictionary did not have it or [`compact`](crate::Dictionary::compact) left it out.
    /// [`TermError::term`](crate::TermError::term) gives its old id. To leave out the quads with such a term instead,
    /// convert each with [`quad`](Remap::quad).
    pub fn dataset(&self, old: &Dataset) -> Result<Dataset, TermError> {
        Ok(Dataset::with_quads(old.indexes(), &self.quads(old)?))
    }

    /// The labels with the new ids of their nodes. A label whose node did not move is left out.
    ///
    /// ```
    /// use lekton_rdf::{BlankScope, Dictionary};
    ///
    /// let mut old = Dictionary::new();
    /// let mut labels = BlankScope::new();
    /// let alice = old.blank(&mut labels, "alice")?;
    ///
    /// let (mut new, ids) = old.compact([alice])?;
    /// let mut labels = ids.blank_scope(&labels)?;
    /// assert_eq!(Some(new.blank(&mut labels, "alice")?), ids.term(alice));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The new scope is full ([`Capacity`](crate::TermErrorKind::Capacity)). It has room for as much as the old one, so that does not
    /// happen to labels that fitted there.
    pub fn blank_scope(&self, old: &BlankScope) -> Result<BlankScope, TermError> {
        let mut moved: Vec<(TermId, &str)> = match &self.moved {
            Moved::ByNumber(_) => old.iter().filter_map(|(node, label)| Some((self.term(node)?, label))).collect(),
            Moved::Few(ids) => ids.iter().filter_map(|(node, new)| Some((*new, old.label(*node)?))).collect(),
        };
        moved.sort_unstable();
        BlankScope::from_ordered(moved, Limit::MOST).map_err(Full::error)
    }
}

// A derive would print every pair of ids.
/// Shows the number of terms that moved.
impl fmt::Debug for Remap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Remap").field("terms", &self.moved.count()).finish_non_exhaustive()
    }
}
