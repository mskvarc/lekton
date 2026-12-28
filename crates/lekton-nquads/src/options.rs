//! The settings of the reader.

use crate::{
    ParseError,
    Statements,
    Syntax,
    cursor::Cursor,
    labels::Labels,
    read::{read_dataset, read_document},
};
use lekton_rdf::{BlankScope, Dataset, Dictionary, Document, Indexes};

/// Reading with settings of the caller's choice.
///
/// [`Options::new`] has the settings that the functions of this crate use. Each setter changes one of them and returns the
/// options, and the methods with the names of the functions read a text.
///
/// ```
/// use lekton_nquads::Options;
/// use lekton_rdf::Indexes;
///
/// // This document is only read and written.
/// let document = Options::new()
///     .indexes(Indexes::MINIMAL)
///     .parse("_:a <http://xmlns.com/foaf/0.1/knows> _:b .")?;
/// print!("{document}");
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct Options {
    /// The syntax of the text.
    syntax: Syntax,
    /// The orders of the dataset, or `None` for the default ones.
    indexes: Option<Indexes>,
    /// The most threads, the calling one included.
    max_threads: usize,
}

impl Options {
    /// The default settings, which read N-Quads. That includes every text of N-Triples.
    ///
    /// ```
    /// use lekton_nquads::Options;
    ///
    /// let document = Options::new().parse("")?;
    /// assert!(document.is_empty());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn new() -> Options {
        Options {
            syntax: Syntax::NQuads,
            indexes: None,
            max_threads: usize::MAX,
        }
    }

    /// Sets the syntax of the text. [`Syntax::NTriples`] refuses a graph name, which is the only difference.
    ///
    /// ```
    /// use lekton_nquads::{Options, Syntax};
    ///
    /// let document = Options::new()
    ///     .syntax(Syntax::NTriples)
    ///     .parse("_:a <http://xmlns.com/foaf/0.1/knows> _:b .")?;
    /// assert_eq!(document.default_graph().len(), 1);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn syntax(self, syntax: Syntax) -> Options {
        Options { syntax, ..self }
    }

    /// Sets the orders in which the dataset of [`parse`](Options::parse) and [`parse_into`](Options::parse_into) keeps its quads.
    ///
    /// ```
    /// use lekton_nquads::Options;
    /// use lekton_rdf::Indexes;
    ///
    /// let options = Options::new().indexes(Indexes::SPOG | Indexes::POSG);
    /// ```
    #[must_use]
    pub const fn indexes(self, indexes: Indexes) -> Options {
        Options {
            indexes: Some(indexes),
            ..self
        }
    }

    /// Sets the most threads that read a text, the calling one included. With 0 or 1 the calling thread reads it alone.
    ///
    /// By default a text of 16 MiB or more is read with several threads, as [`parse`](crate::parse) describes, and a higher
    /// limit than the default never adds one. A program that already spreads its work over the processors, or that may not
    /// start threads, sets 1. Without the feature `std` there is only the calling thread, whatever the limit is.
    ///
    /// ```
    /// use lekton_nquads::Options;
    ///
    /// let document = Options::new()
    ///     .max_threads(1)
    ///     .parse("_:a <http://xmlns.com/foaf/0.1/knows> _:b .")?;
    /// print!("{document}");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn max_threads(self, limit: usize) -> Options {
        Options { max_threads: limit, ..self }
    }

    /// Reads a text into a document, as [`parse`](crate::parse) does.
    ///
    /// ```
    /// use lekton_nquads::Options;
    ///
    /// let document = Options::new().parse("_:a <http://xmlns.com/foaf/0.1/knows> _:b .")?;
    /// assert_eq!(document.len(), 1);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The text breaks the grammar of its syntax, or it holds more terms than a dictionary has room for. The error says where.
    pub fn parse(&self, text: &str) -> Result<Document, ParseError> {
        read_document(text, self.syntax, self.indexes.unwrap_or_default(), self.max_threads)
    }

    /// Reads a text into a dataset whose terms go into a shared dictionary, as [`parse_into`](crate::parse_into) does.
    ///
    /// ```
    /// use lekton_nquads::Options;
    /// use lekton_rdf::{Dictionary, Indexes};
    ///
    /// let options = Options::new().indexes(Indexes::MINIMAL);
    /// let mut dictionary = Dictionary::new();
    /// let mut datasets = Vec::new();
    /// for text in [
    ///     "_:a <http://example.com/p> _:b .",
    ///     "_:a <http://example.com/q> _:b .",
    /// ] {
    ///     datasets.push(options.parse_into(text, &mut dictionary)?);
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The text breaks the grammar of its syntax, or the dictionary is full. The error says where. Terms from before that place stay in
    /// the dictionary. If it is full and several threads read the text, terms from behind that place can be in it too.
    pub fn parse_into(&self, text: &str, dictionary: &mut Dictionary) -> Result<Dataset, ParseError> {
        read_dataset(text, self.syntax, self.indexes.unwrap_or_default(), self.max_threads, dictionary)
    }

    /// Reads one statement after the other, as [`statements`](crate::statements) does. Only the [`Syntax`] of the settings matters.
    ///
    /// ```
    /// use lekton_nquads::{Options, Syntax};
    /// use lekton_rdf::{Dataset, Dictionary};
    ///
    /// let ntriples = Options::new().syntax(Syntax::NTriples);
    /// let mut dictionary = Dictionary::new();
    /// let mut dataset = Dataset::new();
    /// for statement in ntriples.statements("_:a <http://example.com/b> _:c .", &mut dictionary) {
    ///     dataset.insert(statement?.quad().triple());
    /// }
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn statements<'a>(&self, text: &'a str, dictionary: &'a mut Dictionary) -> Statements<'a> {
        Statements::new(Cursor::new(text), self.syntax, dictionary, Labels::Own(BlankScope::new()))
    }

    /// Reads one statement after the other and goes on with the blank nodes of `scope`, as
    /// [`statements_in`](crate::statements_in) does. Only the [`Syntax`] of the settings matters.
    ///
    /// ```
    /// use lekton_nquads::{Options, Syntax};
    /// use lekton_rdf::{BlankScope, Dictionary};
    ///
    /// let ntriples = Options::new().syntax(Syntax::NTriples);
    /// let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
    /// for part in [
    ///     "_:a <http://example.com/b> _:c .",
    ///     "_:c <http://example.com/b> _:a .",
    /// ] {
    ///     for statement in ntriples.statements_in(part, &mut dictionary, &mut labels) {
    ///         statement?;
    ///     }
    /// }
    /// assert_eq!(labels.len(), 2);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn statements_in<'a>(&self, text: &'a str, dictionary: &'a mut Dictionary, scope: &'a mut BlankScope) -> Statements<'a> {
        Statements::new(Cursor::new(text), self.syntax, dictionary, Labels::Lent(scope))
    }
}

/// [`Options::new`].
impl Default for Options {
    fn default() -> Options {
        Options::new()
    }
}

#[cfg(test)]
mod tests;
