//! The store that gives each term its id.

pub(crate) mod arena;
pub(crate) mod blank_scope;
mod built_in;
mod compact;
mod copy;
mod growth;
mod hashing;
mod index_table;
mod intern;
mod limit;
mod literals;
mod lookup;
mod marks;
mod membership;
mod merge;
mod moved;
pub(crate) mod numbering;
pub(crate) mod remap;
mod text_set;
mod used;

use crate::dictionary::{hashing::Hashing, limit::Limit, literals::Literals, numbering::Numbering, text_set::TextSet};
use core::fmt;

/// The terms that ids stand for.
///
/// Adding a term checks it and gives its [`TermId`](crate::TermId). Adding an equal term again gives the same id, so two terms of a
/// dictionary are equal exactly when their ids are. Adding terms never changes the ids that were given
/// before. The order of the ids depends on the calls made and on nothing else. The ids themselves start elsewhere in each
/// dictionary, which [`TermId`](crate::TermId) explains. A clone is the exception. It goes on with the ids of the original, so
/// [new terms of the two get the same ids](crate::TermId#ids-of-a-clone).
///
/// Most programs use the dictionary inside a [`Document`](crate::Document), whose methods of the same names say what each kind of
/// term may hold. The document also has methods for plain texts and numbers. A dictionary of its own serves many datasets that
/// share terms.
///
/// ```
/// use lekton_rdf::{Dataset, Dictionary, Triple, vocab};
///
/// let mut dictionary = Dictionary::new();
/// let name = dictionary.iri("http://xmlns.com/foaf/0.1/name")?;
///
/// let mut datasets = Vec::new();
/// for person in ["Alice", "Bob"] {
///     let node = dictionary.fresh_blank()?;
///     let text = dictionary.literal(person, vocab::xsd::STRING)?;
///     datasets.push(Dataset::from_iter([Triple::new(node, name, text)?]));
/// }
/// assert_eq!(datasets.len(), 2);
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Capacity
///
/// A dictionary has room for 268,435,200 terms of each kind. Its IRIs can have just under 4 GiB of text together, and so can its
/// literals and the labels of one [`BlankScope`](crate::BlankScope). Where a pointer has 32 bits, it is just under 2 GiB. A
/// term counts once, however many quads use it. One that does not fit is refused with an error of the kind
/// [`Capacity`](crate::TermErrorKind::Capacity). These are the limits of today, and a later release can have others.
///
/// # Untrusted input
///
/// With the `std` feature the hash of a dictionary is seeded from the randomness of the operating system, so a file
/// prepared in advance cannot make its terms collide. Without `std` the seed is fixed and prepared input can slow a
/// dictionary down. The hash never affects ids or the order of anything.
///
/// Some targets give the standard library no randomness, `wasm32-unknown-unknown` among them. The seed is then made of
/// memory addresses, which can be the same in every run, so prepared input can slow a dictionary down there with `std` too.
///
/// An attacker who can time a running program may learn the seed, and the hash does not protect against that.
#[derive(Clone, Default)]
pub struct Dictionary {
    /// The seeds of the lookup tables.
    hashing: Hashing,
    /// How much each store takes.
    limit: Limit,
    /// Which ids the terms have.
    numbering: Numbering,
    /// The IRIs that are not built in.
    iris: TextSet,
    /// The number of blank nodes, which have nothing to store.
    blanks: u32,
    /// The literals.
    literals: Literals,
    /// The language tags of the literals, in lowercase.
    languages: TextSet,
}

impl Dictionary {
    /// An empty dictionary. The terms of [`vocab`](crate::vocab) are known to it from the start.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, vocab};
    ///
    /// let dictionary = Dictionary::new();
    /// assert!(dictionary.is_empty());
    /// assert!(dictionary.resolve(vocab::rdf::TYPE).is_some());
    /// ```
    #[must_use]
    pub fn new() -> Dictionary {
        Dictionary::default()
    }

    /// The number of terms that were added. The terms of [`vocab`](crate::vocab) do not count, and a minor release can add
    /// some there.
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, vocab};
    ///
    /// let mut dictionary = Dictionary::new();
    /// dictionary.literal("42", vocab::xsd::INTEGER)?;
    /// assert_eq!(dictionary.len(), 1);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.iris.len() + self.blanks as usize + self.literals.len()
    }

    /// Whether no term was added.
    ///
    /// ```
    /// use lekton_rdf::Dictionary;
    ///
    /// assert!(Dictionary::new().is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

// A derive would print the text of every term.
impl fmt::Debug for Dictionary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dictionary").field("terms", &self.len()).finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
