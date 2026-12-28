//! A dataset with the dictionary its ids belong to.

use crate::{Dataset, Dictionary, Quad, TermId, display::Names};
use core::fmt;

/// A [`Dataset`] together with the [`Dictionary`] its ids belong to.
///
/// Whatever needs the text of the terms takes a view, such as [isomorphism](crate::iso). `&document` converts into one, and
/// [`Document::view`](crate::Document::view) gives it by name. [`Dataset::view`] makes one for a dataset that shares its
/// dictionary with others, or that holds quads of a document. A view borrows what it is made of and is cheap to copy.
///
/// Its `Display` writes the dataset as N-Quads, one line for each quad. Each line is spelled as canonical N-Quads
/// prescribes, but the lines are not sorted and the labels of blank nodes are not canonical, so it is not the canonical form of
/// the dataset as a whole. The view of a document writes the labels of the document, and that of a dataset the ones of what
/// [`Dataset::view`] was given. [`TermId::display`] and its siblings take a view too, so a function with a view writes single
/// statements like the whole.
///
/// ```
/// use lekton_rdf::{DatasetView, TermId};
///
/// fn print_about(view: DatasetView<'_>, subject: TermId) {
///     for quad in view.dataset() {
///         if quad.subject() == subject {
///             println!("{}", quad.display(view));
///         }
///     }
/// }
/// ```
///
/// ```
/// use lekton_rdf::{Dataset, Dictionary, iso};
///
/// let dictionary = Dictionary::new();
/// let (first, second) = (Dataset::new(), Dataset::new());
/// assert!(iso::isomorphic(
///     first.view(&dictionary),
///     second.view(&dictionary)
/// )?);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct DatasetView<'a> {
    /// The quads.
    dataset: &'a Dataset,
    /// The terms of the quads.
    names: Names<'a>,
}

impl<'a> DatasetView<'a> {
    /// What the ids of the quads are written as.
    pub(crate) const fn names(self) -> Names<'a> {
        self.names
    }

    /// The quads.
    ///
    /// ```
    /// use lekton_rdf::DatasetView;
    ///
    /// fn count(view: DatasetView<'_>) -> usize {
    ///     view.dataset().len()
    /// }
    /// ```
    #[must_use]
    pub const fn dataset(self) -> &'a Dataset {
        self.dataset
    }

    /// The dictionary that the ids of the quads belong to.
    ///
    /// It has no labels for blank nodes. To write a term or a quad as the view is written, pass the view itself to
    /// [`TermId::display`] or [`Quad::display`].
    ///
    /// ```
    /// use lekton_rdf::DatasetView;
    ///
    /// fn uses_iri(view: DatasetView<'_>, iri: &str) -> bool {
    ///     let term = view.dictionary().get_iri(iri);
    ///     view.dataset()
    ///         .iter()
    ///         .any(|quad| quad.terms().any(|used| Some(used) == term))
    /// }
    /// ```
    #[must_use]
    pub const fn dictionary(self) -> &'a Dictionary {
        self.names.dictionary()
    }

    /// The first term of the quads that the dictionary does not have, or `None` if it has all of them.
    ///
    /// Such a term comes from another dictionary, and a dataset with one cannot be compared, canonicalized or merged. A document
    /// has none.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Triple, vocab};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let alice = dictionary.iri("http://example.com/alice")?;
    /// let dataset = Dataset::from_iter([Triple::new(alice, vocab::rdf::TYPE, vocab::rdf::LIST)?]);
    /// assert_eq!(dataset.view(&dictionary).unknown_term(), None);
    ///
    /// let wrong_dictionary = Dictionary::new();
    /// assert_eq!(dataset.view(&wrong_dictionary).unknown_term(), Some(alice));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn unknown_term(self) -> Option<TermId> {
        let mut terms = self.dataset.iter().flat_map(Quad::terms);
        terms.find(|term| !self.dictionary().has(*term))
    }
}

impl fmt::Display for DatasetView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for quad in self.dataset {
            self.names.write_statement(quad, f)?;
            f.write_str("\n")?;
        }
        Ok(())
    }
}

// A derive would print every quad and every term.
/// Shows the number of quads.
impl fmt::Debug for DatasetView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DatasetView").field("quads", &self.dataset.len()).finish_non_exhaustive()
    }
}

impl Dataset {
    /// The dataset together with what its ids belong to.
    ///
    /// The view prints as N-Quads, and it is what isomorphism and canonicalization take. `names` is `&dictionary`, or `&document`
    /// for quads that were taken from a document, which are then written with its labels. [`Names`] lists everything that is
    /// taken. The view of a whole [`Document`](crate::Document) comes from [`Document::view`](crate::Document::view).
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Document, Pattern, vocab};
    ///
    /// let mut document = Document::new();
    /// let colours = document.blank("colours")?;
    /// document.add(colours, vocab::rdf::REST, vocab::rdf::NIL)?;
    ///
    /// let found: Dataset = document.scan(Pattern::ANY.subject(colours)).collect();
    /// let text = found.view(&document).to_string();
    /// assert!(text.starts_with("_:colours "));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// Whether the ids belong there is not checked. [`DatasetView::unknown_term`] finds one that does not, and isomorphism and
    /// canonicalization return an error for it.
    #[must_use]
    pub fn view<'a>(&'a self, names: impl Into<Names<'a>>) -> DatasetView<'a> {
        DatasetView {
            dataset: self,
            names: names.into(),
        }
    }
}
