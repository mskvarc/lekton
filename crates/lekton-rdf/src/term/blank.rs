//! A blank node held by a dictionary.

use crate::{Dictionary, TermId};
use core::{
    fmt,
    hash::{Hash, Hasher},
    ptr,
};

/// A blank node (RDF 1.1 Concepts section 3.4).
///
/// A blank node says that something exists without naming it, so there is no text to read. The label that a file used
/// for it is in the [`BlankScope`](crate::BlankScope) of that file.
///
/// A blank node belongs to the data it was read with. Two values are equal when they are the same node of the same
/// dictionary, and nodes of two dictionaries are never equal, whatever their ids are.
///
/// ```
/// use lekton_rdf::{Document, TermRef};
///
/// let mut document = Document::new();
/// let alice = document.blank("alice")?;
/// if let Some(TermRef::Blank(blank)) = document.resolve(alice) {
///     assert_eq!(document.blank_scope().label(blank.id()), Some("alice"));
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct BlankRef<'a> {
    /// The node.
    id: TermId,
    /// The dictionary that holds it, whose address tells nodes of two dictionaries apart.
    dictionary: &'a Dictionary,
}

impl<'a> BlankRef<'a> {
    /// The view of a node of `dictionary`.
    pub(crate) const fn new(id: TermId, dictionary: &'a Dictionary) -> BlankRef<'a> {
        BlankRef { id, dictionary }
    }

    /// The id that was resolved.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, TermRef};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let node = dictionary.fresh_blank()?;
    /// let blank = dictionary.resolve(node).and_then(TermRef::as_blank);
    /// assert_eq!(blank.map(|blank| blank.id()), Some(node));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn id(self) -> TermId {
        self.id
    }
}

/// Shows the id.
impl fmt::Debug for BlankRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlankRef").field("id", &self.id).finish_non_exhaustive()
    }
}

/// Two values are equal if they are the same node of the same dictionary.
impl PartialEq for BlankRef<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && ptr::eq(self.dictionary, other.dictionary)
    }
}

impl Eq for BlankRef<'_> {}

/// Written by hand to agree with the equality.
impl Hash for BlankRef<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        ptr::hash(self.dictionary, state);
    }
}
