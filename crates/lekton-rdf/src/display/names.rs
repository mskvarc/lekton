//! What the ids of a text stand for.

use crate::{
    BlankScope,
    DatasetView,
    Dictionary,
    Document,
    Quad,
    TermId,
    display::spelling::{given_label, write_statement, write_term},
};
use core::fmt;

/// What ids are written as, which is the terms of a dictionary with the labels of their blank nodes.
///
/// A caller seldom names this type. [`TermId::display`], [`Quad::display`], [`Triple::display`](crate::Triple::display),
/// [`GraphView::display`](crate::GraphView::display) and [`Dataset::view`](crate::Dataset::view) take everything that converts
/// into it, and so do [`TermId::display_with`], [`Quad::display_with`] and
/// [`Triple::display_with`](crate::Triple::display_with).
///
/// - `&document`: blank nodes have the labels of the file that was read.
/// - a [`DatasetView`]: blank nodes have the labels that the view itself is written with, so those of the file if it is the
///   view of a document.
/// - `(&dictionary, &scope)`: blank nodes have the labels of a [`BlankScope`] that is kept beside its dictionary.
/// - `&dictionary`: a dictionary has no labels, so each blank node gets `b` and a number.
///
/// A node without a label gets that of the dictionary in every case. A `&mut Document` or an `Arc<Document>` is passed as
/// [`document.view()`](Document::view), and a `&mut Dictionary` or an `Arc<Dictionary>` as `&*dictionary`.
///
/// ```
/// use lekton_rdf::{BlankScope, Dictionary, Document};
///
/// let mut document = Document::new();
/// let alice = document.blank("alice")?;
/// assert_eq!(alice.display(&document).to_string(), "_:alice");
/// assert_eq!(alice.display(document.view()).to_string(), "_:alice");
/// assert_eq!(alice.display(document.dictionary()).to_string(), "_:b0");
///
/// let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
/// let bob = dictionary.blank(&mut labels, "bob")?;
/// assert_eq!(bob.display((&dictionary, &labels)).to_string(), "_:bob");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct Names<'a> {
    /// The terms.
    dictionary: &'a Dictionary,
    /// The labels of the blank nodes, or `None` if they get those of the dictionary.
    labels: Option<&'a BlankScope>,
}

impl<'a> Names<'a> {
    /// The terms of a dictionary, which has labels of its own for blank nodes.
    pub(crate) const fn of_dictionary(dictionary: &'a Dictionary) -> Names<'a> {
        Names { dictionary, labels: None }
    }

    /// The terms of a dictionary with the labels of a scope.
    pub(crate) const fn with_labels(dictionary: &'a Dictionary, labels: &'a BlankScope) -> Names<'a> {
        Names {
            dictionary,
            labels: Some(labels),
        }
    }

    /// The terms.
    pub(crate) const fn dictionary(self) -> &'a Dictionary {
        self.dictionary
    }

    /// Writes one term.
    pub(super) fn write_term(self, term: TermId, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_term_with(term, &no_label, f)
    }

    /// Writes one term, with labels of the caller for the blank nodes that `label` has one for.
    pub(super) fn write_term_with<F, L>(self, term: TermId, label: &F, f: &mut fmt::Formatter<'_>) -> fmt::Result
    where
        F: Fn(TermId) -> Option<L>,
        L: AsRef<str>,
    {
        write_term(
            term,
            self.dictionary,
            &given_label(self.dictionary, &|blank| self.label_or(label(blank), blank)),
            f,
        )
    }

    /// Writes one statement without a line end.
    pub(crate) fn write_statement(self, quad: Quad, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_statement_with(quad, &no_label, f)
    }

    /// Writes one statement without a line end, with labels of the caller for the blank nodes that `label` has one for.
    pub(super) fn write_statement_with<F, L>(self, quad: Quad, label: &F, f: &mut fmt::Formatter<'_>) -> fmt::Result
    where
        F: Fn(TermId) -> Option<L>,
        L: AsRef<str>,
    {
        write_statement(
            quad,
            self.dictionary,
            &given_label(self.dictionary, &|blank| self.label_or(label(blank), blank)),
            f,
        )
    }

    /// The label that the caller gave a blank node, or else the one that the scope has for it.
    fn label_or<L>(self, given: Option<L>, blank: TermId) -> Option<Label<'a, L>> {
        given.map(Label::Given).or_else(|| self.label(blank).map(Label::Kept))
    }

    /// The label that the scope has for a blank node, or `None` for one that it has none for.
    fn label(self, blank: TermId) -> Option<&'a str> {
        self.labels?.label(blank)
    }
}

/// The label of a blank node.
enum Label<'a, L> {
    /// One of the caller.
    Given(L),
    /// The one that a scope has.
    Kept(&'a str),
}

impl<L: AsRef<str>> AsRef<str> for Label<'_, L> {
    fn as_ref(&self) -> &str {
        match self {
            Label::Given(label) => label.as_ref(),
            Label::Kept(label) => label,
        }
    }
}

/// The labels of a caller who gives none.
const fn no_label(_: TermId) -> Option<&'static str> {
    None
}

/// The terms and the labels of the document.
impl<'a> From<&'a Document> for Names<'a> {
    fn from(document: &'a Document) -> Names<'a> {
        document.view().names()
    }
}

/// The terms and the labels that the view is written with.
impl<'a> From<DatasetView<'a>> for Names<'a> {
    fn from(view: DatasetView<'a>) -> Names<'a> {
        view.names()
    }
}

/// The terms, and for each blank node a label of the dictionary.
impl<'a> From<&'a Dictionary> for Names<'a> {
    fn from(dictionary: &'a Dictionary) -> Names<'a> {
        Names::of_dictionary(dictionary)
    }
}

/// The terms of the dictionary with the labels of the scope, which has to belong to it.
impl<'a> From<(&'a Dictionary, &'a BlankScope)> for Names<'a> {
    fn from((dictionary, labels): (&'a Dictionary, &'a BlankScope)) -> Names<'a> {
        Names::with_labels(dictionary, labels)
    }
}

// A derive would print every label.
/// Shows the number of terms.
impl fmt::Debug for Names<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Names").field("terms", &self.dictionary.len()).finish_non_exhaustive()
    }
}
