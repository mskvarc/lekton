//! The labels that one document gives its blank nodes.

use crate::{
    TermId,
    dictionary::{
        growth,
        hashing::Hashing,
        limit::{Full, Limit},
        text_set::{TextKey, TextSet},
    },
    iter::BlankLabels,
};
use alloc::vec::Vec;
use core::fmt;

/// The blank node labels of one document.
///
/// A label such as `_:b0` means something only within its document (RDF 1.1 Concepts section 3.4), so each document has
/// a scope of its own. [`Dictionary::blank`](crate::Dictionary::blank) looks a label up in the scope it is given, and
/// two scopes keep the nodes of two documents apart although both use the same labels.
///
/// A scope also answers which label a node had in the file it came from.
///
/// ```
/// use lekton_rdf::{BlankScope, Dictionary};
///
/// let mut dictionary = Dictionary::new();
/// let mut scope = BlankScope::new();
/// let alice = dictionary.blank(&mut scope, "alice")?;
///
/// assert_eq!(scope.get("alice"), Some(alice));
/// assert_eq!(scope.label(alice), Some("alice"));
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Default)]
pub struct BlankScope {
    /// The seeds of the lookup table.
    hashing: Hashing,
    /// The labels.
    labels: TextSet,
    /// The node of each label, in ascending order.
    nodes: Vec<TermId>,
}

impl BlankScope {
    /// A scope without labels.
    ///
    /// ```
    /// use lekton_rdf::BlankScope;
    ///
    /// assert!(BlankScope::new().is_empty());
    /// ```
    #[must_use]
    pub fn new() -> BlankScope {
        BlankScope::default()
    }

    /// The node that a label names, or `None` for a label that was not used. The label has no leading `_:`.
    ///
    /// ```
    /// use lekton_rdf::BlankScope;
    ///
    /// assert_eq!(BlankScope::new().get("b0"), None);
    /// ```
    #[must_use]
    pub fn get(&self, label: &str) -> Option<TermId> {
        self.find(self.key(label))
    }

    /// The label of a node without the leading `_:`, or `None` for a node that has no label in this scope.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let labelled = document.blank("alice")?;
    /// let fresh = document.fresh_blank()?;
    /// assert_eq!(document.blank_scope().label(labelled), Some("alice"));
    /// assert_eq!(document.blank_scope().label(fresh), None);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn label(&self, blank: TermId) -> Option<&str> {
        self.labels.text(self.place(blank)?)
    }

    /// Each labelled node with its label, in no specified order.
    ///
    /// ```
    /// use lekton_rdf::BlankScope;
    ///
    /// fn print(scope: &BlankScope) {
    ///     for (blank, label) in scope.iter() {
    ///         println!("{blank:?} was read as _:{label}");
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn iter(&self) -> BlankLabels<'_> {
        BlankLabels::new(self.nodes.iter(), self.labels.iter())
    }

    /// The number of labels.
    ///
    /// ```
    /// use lekton_rdf::BlankScope;
    ///
    /// assert_eq!(BlankScope::new().len(), 0);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether there is no label.
    ///
    /// ```
    /// use lekton_rdf::BlankScope;
    ///
    /// assert!(BlankScope::new().is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// A scope with labels of another scope, in the ascending order of their new nodes.
    pub(super) fn from_ordered(labels: Vec<(TermId, &str)>, limit: Limit) -> Result<BlankScope, Full> {
        let mut scope = BlankScope::new();
        for (node, label) in labels {
            let key = scope.key(label);
            scope.add(node, key, limit)?;
        }
        Ok(scope)
    }

    /// The place of a node among the nodes.
    fn place(&self, blank: TermId) -> Option<u32> {
        // The nodes of a file have ids side by side, unless another part of the program added nodes in between.
        let distance = blank.index().checked_sub(self.nodes.first()?.index())?;
        if self.nodes.get(distance as usize) == Some(&blank) {
            return Some(distance);
        }
        u32::try_from(self.nodes.binary_search(&blank).ok()?).ok()
    }

    /// The seeds of the lookup table.
    #[cfg(all(test, feature = "std"))]
    pub(super) fn into_hashing(self) -> Hashing {
        self.hashing
    }

    /// The nodes with the lowest and the highest id.
    pub(super) fn outer_nodes(&self) -> [Option<TermId>; 2] {
        [self.nodes.first().copied(), self.nodes.last().copied()]
    }

    /// A label with its hash, for this scope alone.
    pub(super) fn key<'a>(&self, label: &'a str) -> TextKey<'a> {
        TextKey::new(&self.hashing, label)
    }

    /// The blank node of a label, or `None` if it was not used.
    pub(super) fn find(&self, key: TextKey<'_>) -> Option<TermId> {
        let index = self.labels.index(key)?;
        self.nodes.get(index as usize).copied()
    }

    /// Gives a label that is not here to a node whose id is above that of every other node here.
    pub(super) fn add(&mut self, node: TermId, key: TextKey<'_>, limit: Limit) -> Result<(), Full> {
        self.labels.push(&self.hashing, key, limit)?;
        growth::push(&mut self.nodes, node);
        Ok(())
    }

    /// Gives back the free room of the buffers.
    pub(crate) fn shrink_to_fit(&mut self) {
        self.labels.shrink_to_fit(&self.hashing);
        self.nodes.shrink_to_fit();
    }

    /// The bytes that are allocated and hold nothing.
    #[cfg(test)]
    pub(crate) fn free_room(&self) -> usize {
        self.labels.free_room() + (self.nodes.capacity() - self.nodes.len()) * size_of::<TermId>()
    }
}

// A derive would print every label.
/// Shows the number of labels.
impl fmt::Debug for BlankScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlankScope").field("labels", &self.len()).finish_non_exhaustive()
    }
}

impl<'a> IntoIterator for &'a BlankScope {
    type Item = (TermId, &'a str);
    type IntoIter = BlankLabels<'a>;

    fn into_iter(self) -> BlankLabels<'a> {
        self.iter()
    }
}
