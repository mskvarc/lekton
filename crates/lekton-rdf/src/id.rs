//! The handle of a term and the kind of term it names.

use crate::display::{DisplayTerm, DisplayTermWith, Names};
use core::{fmt, num::NonZeroU32};

/// The number of bits that hold the index of a term within its kind. The bits above hold the kind.
const INDEX_BITS: u32 = 29;

/// The handle of one term in one [`Dictionary`].
///
/// Two terms of a dictionary are equal, as RDF 1.1 Concepts defines term equality, exactly when their ids are equal.
/// Comparing, hashing and copying an id never touches the text of the term, which
/// [`Dictionary::resolve`](crate::Dictionary::resolve) gives.
///
/// An id means nothing without its dictionary, as an index means nothing without its `Vec`. A
/// [`Document`](crate::Document) keeps its dictionary and its quads together, so that an id has one obvious owner. The
/// constants in [`vocab`](crate::vocab) are the exception, because they name the same term in every dictionary.
///
/// The order of ids is fixed within one dictionary and otherwise unspecified. It is not the order of the terms' text. The
/// number that `Debug` shows can differ each time a program runs, and so can the hash of an id.
///
/// ```
/// use lekton_rdf::Document;
///
/// let mut document = Document::new();
/// let alice = document.iri("http://example.com/alice")?;
/// let bob = document.iri("http://example.com/bob")?;
/// assert_ne!(alice, bob);
/// assert_eq!(alice, document.iri("http://example.com/alice")?);
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// # Ids of another dictionary
///
/// Using an id with a dictionary it does not belong to is a mistake that the compiler does not see. It shows when the program
/// runs, because the id names no term there.
///
/// | The foreign id goes to | What happens |
/// | --- | --- |
/// | [`Dictionary::resolve`], [`Remap::term`] | `None` |
/// | [`TermId::display`] | `<unknown term>` |
/// | [`Dataset::scan`] and the other queries | no quads |
/// | [`Document::add`], [`Document::add_to_graph`], [`Document::insert`], [`Document::insert_all`], [`Document::extract`], [`Document::from_parts`] | [`UnknownTerm`] |
/// | [`Document::remove`], [`Document::remove_matching`] | nothing is removed |
/// | [`Dictionary::literal`], as the datatype | [`UnknownTerm`] |
/// | [`Dictionary::blank`], in the scope | [`UnknownTerm`] |
/// | [`Remap::dataset`], in the dataset | [`UnknownTerm`] |
/// | isomorphism and canonicalization, in a view | an error |
///
/// With the feature `std`, each new dictionary gives out ids from a random start, so that its ids are not those of another one.
/// This finds nearly every mistake and is no guarantee. A foreign id can still fall among the ids given out here and then
/// names another term. For a dictionary with a thousand terms of its kind this happens to one id in 270,000, and for one with ten
/// million to one in 27. Without `std` every dictionary starts alike, and a foreign id is noticed only if this dictionary has too
/// few terms to have given it out.
///
/// [`Dataset::insert`] takes every id, because a dataset on its own has no dictionary to ask.
///
/// The document that [`Document::extract`] or [`Document::compact`] returns has a dictionary of its own, so the ids from before
/// are foreign to it.
///
/// # Ids of a clone
///
/// A clone of a [`Document`](crate::Document) or a [`Dictionary`] has the same terms under the same ids, so an id from before
/// serves in both. Both then go on with the same numbers. An id that one of the two gives to a new term is therefore the id
/// of another term as soon as the other gets as many new terms of its kind, and no error shows it. Unlike the exceptions
/// above this happens every time.
///
/// A program that adds terms to both keeps the ids of each apart, or takes a copy with ids of its own from
/// [`Document::compact`], which returns the new id of each term too.
///
/// [`Document::add`]: crate::Document::add
/// [`Document::add_to_graph`]: crate::Document::add_to_graph
/// [`Dataset::insert`]: crate::Dataset::insert
/// [`Dataset::scan`]: crate::Dataset::scan
/// [`Dictionary`]: crate::Dictionary
/// [`Dictionary::blank`]: crate::Dictionary::blank
/// [`Dictionary::literal`]: crate::Dictionary::literal
/// [`Dictionary::resolve`]: crate::Dictionary::resolve
/// [`Document::compact`]: crate::Document::compact
/// [`Document::extract`]: crate::Document::extract
/// [`Document::from_parts`]: crate::Document::from_parts
/// [`Document::insert`]: crate::Document::insert
/// [`Document::insert_all`]: crate::Document::insert_all
/// [`Document::remove`]: crate::Document::remove
/// [`Document::remove_matching`]: crate::Document::remove_matching
/// [`Remap::dataset`]: crate::Remap::dataset
/// [`Remap::term`]: crate::Remap::term
/// [`UnknownTerm`]: crate::TermErrorKind::UnknownTerm
// The equality has to be a derived one, because only then a constant of `vocab` can stand in a `match`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TermId(NonZeroU32);

impl TermId {
    /// The number of terms that a dictionary can hold of each kind. Every index is below it.
    pub(crate) const INDEX_LIMIT: u32 = 1 << INDEX_BITS;

    /// The number of IRI ids that are kept for the constants of [`vocab`](crate::vocab). The IRIs that are added to a
    /// dictionary come after them.
    pub(crate) const VOCABULARY_LIMIT: u32 = 256;

    /// The id of the term of this kind at `index`, or `None` from [`INDEX_LIMIT`](TermId::INDEX_LIMIT) on.
    pub(crate) const fn new(kind: TermKind, index: u32) -> Option<TermId> {
        if index < TermId::INDEX_LIMIT { Some(TermId::pack(kind, index)) } else { None }
    }

    /// The bits of a kind above those of an index, which has to be below [`INDEX_LIMIT`](TermId::INDEX_LIMIT).
    const fn pack(kind: TermKind, index: u32) -> TermId {
        let kind_bits = match kind {
            TermKind::Iri => 1,
            TermKind::Blank => 2,
            TermKind::Literal => 3,
        } << INDEX_BITS;
        // One less than the bits of a kind is not negative, so the sum is `kind_bits + index`.
        TermId(NonZeroU32::MIN.saturating_add(kind_bits - 1 + index))
    }

    /// The id of the built-in IRI at `index` of the static vocabulary table.
    pub(crate) const fn vocabulary(index: u8) -> TermId {
        TermId::pack(TermKind::Iri, index as u32)
    }

    /// Whether the index is one of those that are kept for the constants of [`vocab`](crate::vocab).
    pub(crate) const fn is_built_in(self) -> bool {
        self.is_iri() && self.index() < TermId::VOCABULARY_LIMIT
    }

    /// The kind of term this id names, which needs no dictionary.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermKind};
    ///
    /// let mut document = Document::new();
    /// assert_eq!(document.fresh_blank()?.kind(), TermKind::Blank);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn kind(self) -> TermKind {
        match self.0.get() >> INDEX_BITS {
            1 => TermKind::Iri,
            2 => TermKind::Blank,
            _ => TermKind::Literal,
        }
    }

    /// Whether the term is an IRI.
    ///
    /// ```
    /// use lekton_rdf::vocab;
    ///
    /// assert!(vocab::rdf::TYPE.is_iri());
    /// ```
    #[must_use]
    pub const fn is_iri(self) -> bool {
        matches!(self.kind(), TermKind::Iri)
    }

    /// Whether the term is a blank node.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// assert!(document.blank("b0")?.is_blank());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn is_blank(self) -> bool {
        matches!(self.kind(), TermKind::Blank)
    }

    /// Whether the term is a literal.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// assert!(document.string("Alice")?.is_literal());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn is_literal(self) -> bool {
        matches!(self.kind(), TermKind::Literal)
    }

    /// The term as N-Quads writes it, spelled as canonical N-Quads prescribes.
    ///
    /// `names` is what the id belongs to, which is `&document`, `&dictionary` or a [`DatasetView`](crate::DatasetView).
    /// [`Names`] lists everything that is taken. With a document, a blank node has the label of the file, and
    /// [`Quad::display_with`](crate::Quad::display_with) says how nodes with similar labels are told apart.
    ///
    /// A dictionary has no labels, so with one a blank node is written as `_:b` and a number, which is unique there and never
    /// changes. It can be the label of another blank node in the file, and a node of another dictionary can have the same text,
    /// so the texts of two dictionaries do not belong into one file. A node that has no label in a document is written like this
    /// too.
    ///
    /// A term that is not there is written as `<unknown term>`, which no N-Quads parser accepts. Both texts can change between
    /// releases.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let answer = document.integer(42)?;
    /// assert_eq!(
    ///     answer.display(&document).to_string(),
    ///     "\"42\"^^<http://www.w3.org/2001/XMLSchema#integer>"
    /// );
    ///
    /// let (first, second) = (document.blank("b1")?, document.blank("b0")?);
    /// assert_eq!(first.display(&document).to_string(), "_:b1");
    /// assert_eq!(second.display(&document).to_string(), "_:b0");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn display<'a>(self, names: impl Into<Names<'a>>) -> DisplayTerm<'a> {
        DisplayTerm::new(self, names.into())
    }

    /// The term as [`display`](TermId::display) writes it, with a label of the caller for a blank node.
    ///
    /// `label` returns a label without the leading `_:`, or `None` for a node that keeps the label that
    /// [`display`](TermId::display) writes. [`Quad::display_with`](crate::Quad::display_with) says how nodes with similar labels
    /// are told apart, and which labels to give.
    ///
    /// ```
    /// use lekton_rdf::Dictionary;
    ///
    /// let mut dictionary = Dictionary::new();
    /// let node = dictionary.fresh_blank()?;
    /// let text = node.display_with(&dictionary, |_| Some("person"));
    /// assert_eq!(text.to_string(), "_:person");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn display_with<'a, F, L>(self, names: impl Into<Names<'a>>, label: F) -> DisplayTermWith<'a, F>
    where
        F: Fn(TermId) -> Option<L>,
        L: AsRef<str>,
    {
        DisplayTermWith::new(self, names.into(), label)
    }

    /// The id as a number, which is never 0. The order of the numbers is that of the ids.
    pub(crate) const fn to_bits(self) -> u32 {
        self.0.get()
    }

    /// The id with these bits, or `None` for 0. They have to come from [`to_bits`](TermId::to_bits).
    pub(crate) fn from_bits(bits: u32) -> Option<TermId> {
        NonZeroU32::new(bits).map(TermId)
    }

    /// The index of the term within its kind, which the [`Numbering`](crate::dictionary::numbering::Numbering) of its dictionary
    /// relates to its place there.
    pub(crate) const fn index(self) -> u32 {
        self.0.get() & (TermId::INDEX_LIMIT - 1)
    }
}

/// Shows the kind and a number that tells the terms of a kind apart. The text of the term needs the dictionary.
impl fmt::Debug for TermId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self.kind() {
            TermKind::Iri => "Iri",
            TermKind::Blank => "Blank",
            TermKind::Literal => "Literal",
        };
        f.debug_tuple(kind).field(&self.index()).finish()
    }
}

/// The kinds of RDF terms (RDF 1.1 Concepts section 3.1).
///
/// [`TermId::kind`] gives it without the dictionary, and [`TermRef`](crate::TermRef) has a variant for each kind with the
/// text of the term.
///
/// The enum is non-exhaustive, because a later version of RDF can add a kind.
///
/// ```
/// use lekton_rdf::{TermKind, vocab};
///
/// assert_eq!(vocab::xsd::INTEGER.kind(), TermKind::Iri);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum TermKind {
    /// An IRI (section 3.2).
    Iri,
    /// A blank node (section 3.4).
    Blank,
    /// A literal (section 3.3).
    Literal,
}

impl TermKind {
    /// The name of the kind for a sentence.
    pub(crate) const fn with_article(self) -> &'static str {
        match self {
            TermKind::Iri => "an IRI",
            TermKind::Blank => "a blank node",
            TermKind::Literal => "a literal",
        }
    }
}

#[cfg(test)]
mod tests;
