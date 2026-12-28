//! Quads together with the terms and labels they were read with.

mod compact;
mod edit;
mod extract;
mod lookup;
mod merge;
mod numbers;
mod query;
mod terms;

use crate::{BlankScope, Dataset, DatasetView, Dictionary, Indexes, TermError};
use core::{fmt, mem};

/// An RDF dataset that owns its terms, which is what a parser returns and what most programs work with.
///
/// A document holds a [`Dataset`] with the quads, the [`Dictionary`] that their ids belong to, and the [`BlankScope`]
/// with the labels of its blank nodes. The methods of the document add, find and remove terms and quads.
///
/// [`extract`](Document::extract) returns a new document with some of the quads, and [`compact`](Document::compact) one with all
/// quads and without the terms that none uses. Both give the new id of each term and leave this document as it is.
///
/// Reading does not change a document. [`get_iri`](Document::get_iri) and its siblings find the id of a term that is there,
/// [`scan`](Document::scan), [`objects`](Document::objects) and others answer queries with ids, and
/// [`resolve`](Document::resolve) turns an id into its term.
///
/// Its `Display` writes the document as N-Quads, one line for each quad. A document without named graphs is therefore
/// written as N-Triples. Each line is spelled as canonical N-Quads prescribes, but the lines are not sorted. They do not have
/// the order in which the quads were added, and the order can change between releases. Two documents that say the same can
/// therefore print differently. The crate `lekton-canon` gives the text to compare, hash or sign.
///
/// Blank nodes keep the labels of the file that was read. A node without a label gets one that no other node of the document
/// has, and [`Quad::display_with`](crate::Quad::display_with) says what happens if the file uses it too.
/// [`TermId::display`](crate::TermId::display) and [`Quad::display`](crate::Quad::display) write the same labels if they are
/// given the document. Two documents can use one label for different nodes, so [`merge`](Document::merge) them before their
/// text goes into one file.
///
/// ```
/// use lekton_rdf::Document;
///
/// let mut document = Document::new();
/// let alice = document.iri("http://example.com/alice")?;
/// let name = document.iri("http://xmlns.com/foaf/0.1/name")?;
/// let text = document.string("Alice")?;
/// document.add(alice, name, text)?;
///
/// assert_eq!(
///     document.to_string(),
///     "<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> \"Alice\" .\n"
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// `Document` has no `==`, because the ids and the blank node labels of two documents that say the same can differ.
/// [`iso::isomorphic`](crate::iso::isomorphic) compares them.
///
/// Every quad of a document consists of terms of its dictionary. [`insert`](Document::insert) returns an error for a term that
/// the document does not have, which an id of another document is. [`TermId`](crate::TermId) describes the exceptions.
///
/// # Clones
///
/// A clone has the same terms under the same ids, so an id from before serves in both. New terms of the two get the same ids
/// too, although they are different terms, and no error shows an id that is used with the wrong one. So keep the ids of new
/// terms with the document they came from. [`compact`](Document::compact) makes a copy with ids of its own.
#[derive(Clone, Debug, Default)]
pub struct Document {
    /// The terms.
    dictionary: Dictionary,
    /// The quads.
    dataset: Dataset,
    /// The labels of the blank nodes.
    blank_scope: BlankScope,
}

impl Document {
    /// An empty document.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// assert!(Document::new().is_empty());
    /// ```
    #[must_use]
    pub fn new() -> Document {
        Document::default()
    }

    /// An empty document whose dataset keeps its quads in the given orders.
    ///
    /// ```
    /// use lekton_rdf::{Document, Indexes};
    ///
    /// // This document is only built and written.
    /// let document = Document::with_indexes(Indexes::MINIMAL);
    /// assert!(document.is_empty());
    /// ```
    #[must_use]
    pub fn with_indexes(indexes: Indexes) -> Document {
        Document {
            dataset: Dataset::with_indexes(indexes),
            ..Document::default()
        }
    }

    /// A document of parts that belong together, which are the terms, the quads and the labels of the blank nodes.
    ///
    /// Every id in `dataset` and `blank_scope` has to be an id of `dictionary`. A program that reads statement by statement has
    /// such parts at the end. A new [`BlankScope`] serves for nodes without labels.
    ///
    /// [`into_parts`](Document::into_parts) gives the parts back.
    ///
    /// ```
    /// use lekton_rdf::{BlankScope, Dataset, Dictionary, Document, Triple, vocab};
    ///
    /// let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
    /// let person = dictionary.blank(&mut labels, "person")?;
    /// let name = dictionary.literal("Alice", vocab::xsd::STRING)?;
    /// let dataset = Dataset::from_iter([Triple::new(person, vocab::rdfs::LABEL, name)?]);
    ///
    /// let document = Document::from_parts(dictionary, dataset, labels)?;
    /// assert_eq!(document.get_blank("person"), Some(person));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A quad or a label has an id that is not in `dictionary`
    /// ([`UnknownTerm`](crate::TermErrorKind::UnknownTerm)).
    pub fn from_parts(dictionary: Dictionary, dataset: Dataset, blank_scope: BlankScope) -> Result<Document, TermError> {
        for quad in &dataset {
            dictionary.check_quad(quad)?;
        }
        for (node, _) in &blank_scope {
            dictionary.check_term(node)?;
        }
        Ok(Document {
            dictionary,
            dataset,
            blank_scope,
        })
    }

    /// The terms, the quads and the labels of the blank nodes, as [`from_parts`](Document::from_parts) takes them.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let person = document.blank("person")?;
    /// document.add(person, vocab::rdf::TYPE, vocab::rdfs::RESOURCE)?;
    ///
    /// let (dictionary, dataset, labels) = document.into_parts();
    /// for quad in &dataset {
    ///     println!("{}", quad.display((&dictionary, &labels)));
    /// }
    ///
    /// let document = Document::from_parts(dictionary, dataset, labels)?;
    /// assert_eq!(document.get_blank("person"), Some(person));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// [`take_dataset`](Document::take_dataset) and [`take_blank_scope`](Document::take_blank_scope) take one part out of a
    /// document that is filled again.
    #[must_use]
    pub fn into_parts(self) -> (Dictionary, Dataset, BlankScope) {
        (self.dictionary, self.dataset, self.blank_scope)
    }

    /// Takes the quads out, and leaves a document that keeps its terms and has no quads and no labels.
    ///
    /// This is how code that fills a document fills many datasets that share a dictionary. No term is copied. A label belongs
    /// to the quads that were taken, so it names another node from now on. [`take_blank_scope`](Document::take_blank_scope)
    /// comes before this call if the labels are needed. The document keeps the [`Indexes`] of its dataset.
    /// If it is not filled again, [`into_parts`](Document::into_parts) gives all of it at once.
    ///
    /// ```
    /// use lekton_rdf::{Document, TermError, vocab};
    ///
    /// fn add_person(document: &mut Document, name: &str) -> Result<(), TermError> {
    ///     let person = document.blank("person")?;
    ///     let text = document.string(name)?;
    ///     document.add(person, vocab::rdfs::LABEL, text)?;
    ///     Ok(())
    /// }
    ///
    /// let mut document = Document::new();
    /// let mut datasets = Vec::new();
    /// for name in ["Alice", "Bob"] {
    ///     add_person(&mut document, name)?;
    ///     datasets.push(document.take_dataset());
    /// }
    /// let (dictionary, ..) = document.into_parts();
    /// // Two persons and two names.
    /// assert_eq!(dictionary.len(), 4);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use = "the document has lost the quads that are returned"]
    pub fn take_dataset(&mut self) -> Dataset {
        self.blank_scope = BlankScope::new();
        let indexes = self.dataset.indexes();
        mem::replace(&mut self.dataset, Dataset::with_indexes(indexes))
    }

    /// Takes the labels of the blank nodes out, and leaves a document whose nodes have none.
    ///
    /// The nodes stay, and so do the quads. A label names another node from now on.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let alice = document.blank("alice")?;
    /// let labels = document.take_blank_scope();
    /// assert_eq!(labels.get("alice"), Some(alice));
    /// assert_ne!(document.blank("alice")?, alice);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use = "the document has lost the labels that are returned"]
    pub fn take_blank_scope(&mut self) -> BlankScope {
        mem::take(&mut self.blank_scope)
    }

    /// The quads together with their terms and labels, as isomorphism, canonicalization and the methods that write take them.
    ///
    /// `&document` converts into what they take by itself. This method is for what does not, such as an `Arc<Document>`.
    ///
    /// ```
    /// use lekton_rdf::{Document, iso};
    /// use std::sync::Arc;
    ///
    /// fn is_current(served: &Arc<Document>, latest: &Document) -> anyhow::Result<bool> {
    ///     Ok(iso::isomorphic(served.view(), latest)?)
    /// }
    /// ```
    #[must_use]
    pub fn view(&self) -> DatasetView<'_> {
        self.dataset.view((&self.dictionary, &self.blank_scope))
    }

    /// The quads of the document, for what takes a [`Dataset`]. The document answers queries itself, as with
    /// [`scan`](Document::scan).
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Document};
    ///
    /// fn is_indexed_alike(document: &Document, dataset: &Dataset) -> bool {
    ///     document.dataset().indexes() == dataset.indexes()
    /// }
    /// ```
    #[must_use]
    pub fn dataset(&self) -> &Dataset {
        &self.dataset
    }

    /// The terms of the document, for what takes a [`Dictionary`]. The document finds and resolves terms itself, as with
    /// [`resolve`](Document::resolve).
    ///
    /// ```
    /// use lekton_rdf::{Dictionary, Document, Remap, TermError};
    ///
    /// fn collect_terms(all: &mut Dictionary, document: &Document) -> Result<Remap, TermError> {
    ///     all.merge(document.dictionary())
    /// }
    /// ```
    #[must_use]
    pub fn dictionary(&self) -> &Dictionary {
        &self.dictionary
    }

    /// The labels of the blank nodes, as the file that was read had them.
    ///
    /// ```
    /// use lekton_rdf::Document;
    ///
    /// let mut document = Document::new();
    /// let alice = document.blank("alice")?;
    /// assert_eq!(document.blank_scope().get("alice"), Some(alice));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn blank_scope(&self) -> &BlankScope {
        &self.blank_scope
    }
}

impl fmt::Display for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.view(), f)
    }
}

/// The quads and the terms of the document.
impl<'a> From<&'a Document> for DatasetView<'a> {
    fn from(document: &'a Document) -> DatasetView<'a> {
        document.view()
    }
}
