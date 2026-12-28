//! Reading one statement after the other.

use crate::{Options, ParseError, Statement, Syntax, cursor::Cursor, grammar::read_statement, labels::Labels, repetition::LastTerms};
use alloc::vec::Vec;
use core::{fmt, iter::FusedIterator};
use lekton_rdf::{BlankScope, Dictionary, Quad};

/// Reads N-Quads one statement at a time, with the place of each in the text.
///
/// The terms go into `dictionary`, and the labels of the blank nodes are kept until
/// [`into_blank_scope`](Statements::into_blank_scope) gives them. This is for a program that looks at each statement once,
/// that relates what it finds to a place in the text, or that adds the statements to a dataset it already has.
/// [`parse`](crate::parse) is simpler when none of this is needed.
///
/// Each call reads a document of its own, so `_:a` in two texts becomes two nodes. A file that is read in parts, such as line
/// by line, is read with [`statements_in`], which passes the labels on.
///
/// The text is read on the calling thread, however long it is.
///
/// ```
/// use lekton_rdf::{Dataset, Dictionary, Indexes};
///
/// let text = "<http://example.com/a> <http://example.com/b> <http://example.com/c> .";
/// let mut dictionary = Dictionary::new();
/// let mut dataset = Dataset::with_indexes(Indexes::MINIMAL);
/// for statement in lekton_nquads::statements(text, &mut dictionary) {
///     dataset.insert(statement?.quad());
/// }
/// assert_eq!(dataset.len(), 1);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[must_use]
pub fn statements<'a>(text: &'a str, dictionary: &'a mut Dictionary) -> Statements<'a> {
    Options::new().statements(text, dictionary)
}

/// Reads N-Quads one statement at a time, as [`statements`] does, and goes on with the blank nodes of `scope`.
///
/// A label that `scope` has names the node it has there, and the other labels of the text are added to it. A text continues a
/// document in this way whose earlier part was read with the same scope. `scope` has to belong to `dictionary`.
///
/// The span of a statement and the span, line and column of an error count from the start of the text, so the caller adds what
/// came before it.
///
/// This loop reads the parts of a file into one document. The scope has their labels, also when a mistake ends the loop early.
///
/// ```
/// use lekton_rdf::{BlankScope, Dataset, Dictionary, Document};
///
/// let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
/// let mut dataset = Dataset::new();
/// for part in [
///     "_:a <http://example.com/knows> _:b .",
///     "_:b <http://example.com/knows> _:a .",
/// ] {
///     for statement in lekton_nquads::statements_in(part, &mut dictionary, &mut labels) {
///         dataset.insert(statement?.quad());
///     }
/// }
/// let document = Document::from_parts(dictionary, dataset, labels)?;
/// assert_eq!(document.len(), 2);
/// assert_eq!(document.blank_scope().len(), 2);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[must_use]
pub fn statements_in<'a>(text: &'a str, dictionary: &'a mut Dictionary, scope: &'a mut BlankScope) -> Statements<'a> {
    Options::new().statements_in(text, dictionary, scope)
}

/// The statements of a text, in the order in which it has them. [`statements`] and [`statements_in`] return it.
///
/// Each item is a [`Statement`] or the first [`ParseError`], after which the iterator ends.
///
/// The iterator borrows the dictionary for as long as it lives. A loop that needs a term calls `next` itself and reads the
/// dictionary through [`dictionary`](Statements::dictionary).
///
/// ```
/// use lekton_rdf::Dictionary;
///
/// let text = "<http://example.com/a> <http://example.com/b> <http://example.com/c> .";
/// let mut dictionary = Dictionary::new();
/// let mut statements = lekton_nquads::statements(text, &mut dictionary);
/// while let Some(statement) = statements.next() {
///     let subject = statement?.quad().subject();
///     let names = (statements.dictionary(), statements.blank_scope());
///     println!("{}", subject.display(names));
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
pub struct Statements<'a> {
    /// The text and how far it is read.
    cursor: Cursor<'a>,
    /// The syntax of the text.
    syntax: Syntax,
    /// Where the terms go.
    dictionary: &'a mut Dictionary,
    /// The labels of the blank nodes.
    labels: Labels<'a>,
    /// Terms of the statement before.
    last: LastTerms<'a>,
}

impl<'a> Statements<'a> {
    /// Starts anywhere in a text, with the labels that are known there.
    pub(crate) fn new(cursor: Cursor<'a>, syntax: Syntax, dictionary: &'a mut Dictionary, labels: Labels<'a>) -> Statements<'a> {
        Statements {
            cursor,
            syntax,
            dictionary,
            labels,
            last: LastTerms::default(),
        }
    }

    /// The quads of every statement from `cursor` on, or the first mistake. `labels` has those that are known there and gets
    /// the others.
    pub(crate) fn read_all(cursor: Cursor<'a>, syntax: Syntax, dictionary: &'a mut Dictionary, labels: &'a mut BlankScope) -> Result<Vec<Quad>, ParseError> {
        let statements = Statements::new(cursor, syntax, dictionary, Labels::Lent(labels));
        statements.map(|statement| statement.map(|statement| statement.quad())).collect()
    }

    /// The dictionary, with the terms of every statement read so far.
    ///
    /// A `for` loop borrows the iterator, so a loop that needs the dictionary uses `while let`.
    ///
    /// ```
    /// use lekton_rdf::Dictionary;
    ///
    /// let text = "<http://example.com/a> <http://example.com/b> <http://example.com/c> .";
    /// let mut dictionary = Dictionary::new();
    /// let mut statements = lekton_nquads::statements(text, &mut dictionary);
    /// while let Some(statement) = statements.next() {
    ///     let quad = statement?.quad();
    ///     println!(
    ///         "{}",
    ///         quad.display((statements.dictionary(), statements.blank_scope()))
    ///     );
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn dictionary(&self) -> &Dictionary {
        self.dictionary
    }

    /// The blank node labels of every statement read so far, and those that the scope given to [`statements_in`] had
    /// before.
    ///
    /// ```
    /// use lekton_rdf::Dictionary;
    ///
    /// let mut dictionary = Dictionary::new();
    /// let mut statements =
    ///     lekton_nquads::statements("_:a <http://example.com/b> _:c .", &mut dictionary);
    /// for statement in &mut statements {
    ///     statement?;
    /// }
    /// assert_eq!(statements.blank_scope().len(), 2);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn blank_scope(&self) -> &BlankScope {
        self.labels.scope()
    }

    /// Ends the reading and gives the blank node labels of every statement read so far.
    ///
    /// With them, a dataset that was filled statement by statement becomes a [`Document`](lekton_rdf::Document). After
    /// [`statements_in`] the labels are in the scope of the caller, and this gives a copy.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Document, Indexes};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let mut dataset = Dataset::with_indexes(Indexes::MINIMAL);
    /// let mut statements =
    ///     lekton_nquads::statements("_:a <http://example.com/b> _:c .", &mut dictionary);
    /// for statement in &mut statements {
    ///     dataset.insert(statement?.quad());
    /// }
    ///
    /// let labels = statements.into_blank_scope();
    /// let document = Document::from_parts(dictionary, dataset, labels)?;
    /// assert!(document.blank_scope().get("a").is_some());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn into_blank_scope(self) -> BlankScope {
        self.labels.into_scope()
    }
}

impl Iterator for Statements<'_> {
    type Item = Result<Statement, ParseError>;

    fn next(&mut self) -> Option<Result<Statement, ParseError>> {
        if !self.cursor.skip_to_statement() {
            return None;
        }
        let read = read_statement(&mut self.cursor, self.syntax, self.dictionary, &mut self.labels, &mut self.last);
        Some(read.map_err(|fault| {
            self.cursor.finish();
            ParseError::new(self.cursor.text(), fault)
        }))
    }
}

impl FusedIterator for Statements<'_> {}

// A derive would print the whole text and the whole dictionary.
/// Shows the syntax and the number of bytes that are not read yet.
impl fmt::Debug for Statements<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Statements")
            .field("syntax", &self.syntax)
            .field("unread", &self.cursor.rest().len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
