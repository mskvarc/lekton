//! What stops the reader.

pub(crate) mod defect;
pub(crate) mod kind;
mod place;

use crate::{
    ParseErrorKind,
    error::{defect::Defect, place::Place},
};
use alloc::{boxed::Box, string::ToString};
use core::{error::Error, fmt, ops::Range};

/// The text is not RDF 1.1 N-Quads or N-Triples, whichever was asked for, or its terms do not fit into a dictionary.
///
/// The error displays as a sentence with the line, the column, what is wrong and what is allowed there. A program that
/// marks the place in an editor uses [`span`](ParseError::span), or [`line`](ParseError::line) and
/// [`column`](ParseError::column), and shows the [`message`](ParseError::message), which is the sentence without the place.
///
/// ```
/// use lekton_nquads::ParseErrorKind;
///
/// let text = "<http://example.com/a> <http://example.com/b> \"c\" .\n<http://example.com/a> .\n";
/// if let Err(error) = lekton_nquads::parse(text) {
///     assert_eq!(error.kind(), ParseErrorKind::UnexpectedToken);
///     assert_eq!((error.line(), error.column()), (2, 24));
///     assert_eq!(text.get(error.span()), Some("."));
///     println!("{error}");
/// }
/// ```
#[derive(Clone)]
pub struct ParseError {
    /// What is wrong.
    defect: Defect,
    /// The defect as a sentence.
    message: Box<str>,
    /// The bytes at fault.
    span: Range<usize>,
    /// The line and the column of the first of them.
    place: Place,
}

impl ParseError {
    /// The error of a fault in `text`, whose line is counted here.
    #[cold]
    pub(crate) fn new(text: &str, fault: Fault) -> ParseError {
        ParseError {
            place: Place::of(text, fault.span.start),
            message: fault.defect.to_string().into(),
            defect: fault.defect,
            span: fault.span,
        }
    }

    /// What is wrong.
    ///
    /// ```
    /// use lekton_nquads::ParseErrorKind;
    ///
    /// let refused = lekton_nquads::parse("<alice> <http://example.com/b> _:c .").err();
    /// assert_eq!(
    ///     refused.map(|error| error.kind()),
    ///     Some(ParseErrorKind::InvalidIri)
    /// );
    /// ```
    #[must_use]
    pub const fn kind(&self) -> ParseErrorKind {
        self.defect.kind()
    }

    /// The bytes of the text that are at fault, from a single character to a whole term. The range is empty where a line ends
    /// before its statement does.
    ///
    /// ```
    /// let text = "\"a\" <http://example.com/b> _:c .";
    /// let refused = lekton_nquads::parse(text).err();
    /// assert_eq!(
    ///     refused.and_then(|error| text.get(error.span())),
    ///     Some("\"a\"")
    /// );
    /// ```
    #[must_use]
    pub const fn span(&self) -> Range<usize> {
        self.span.start..self.span.end
    }

    /// The line in which the span starts. The first line is 1. If only a part of a file was read, it is the first line of that
    /// part.
    ///
    /// ```
    /// let refused = lekton_nquads::parse("# a comment\n_:a").err();
    /// assert_eq!(refused.map(|error| error.line()), Some(2));
    /// ```
    #[must_use]
    pub const fn line(&self) -> usize {
        self.place.line
    }

    /// The column at which the span starts, in characters. The first column is 1.
    ///
    /// ```
    /// let refused = lekton_nquads::parse("  \"a\" <http://example.com/b> _:c .").err();
    /// assert_eq!(refused.map(|error| error.column()), Some(3));
    /// ```
    #[must_use]
    pub const fn column(&self) -> usize {
        self.place.column
    }

    /// What is wrong and what is allowed there, as a sentence without the line and the column.
    ///
    /// ```
    /// fn report(path: &str, text: &str) {
    ///     if let Err(error) = lekton_nquads::parse(text) {
    ///         let (line, column) = (error.line(), error.column());
    ///         eprintln!("{path}:{line}:{column}: {}", error.message());
    ///     }
    /// }
    ///
    /// let refused = lekton_nquads::parse("_:a <http://example.com/b> _:c").err();
    /// assert_eq!(
    ///     refused.as_ref().map(|error| error.message()),
    ///     Some("the line ends without the dot of its statement")
    /// );
    /// ```
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

// A derive would tell two errors about one text apart, because the id of a refused datatype is another one in each dictionary.
/// Two errors are equal if their kinds, their places and their messages are.
impl PartialEq for ParseError {
    fn eq(&self, other: &ParseError) -> bool {
        self.kind() == other.kind() && self.span == other.span && self.place == other.place && self.message == other.message
    }
}

impl Eq for ParseError {}

// A derive would print a refused term in full.
/// Shows the kind, the place and the message.
impl fmt::Debug for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParseError")
            .field("kind", &self.kind())
            .field("span", &self.span())
            .field("line", &self.line())
            .field("column", &self.column())
            .field("message", &self.message())
            .finish()
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at line {}, column {}, {}", self.place.line, self.place.column, self.message)
    }
}

impl Error for ParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.defect.source()
    }
}

/// What is wrong and where, before anyone asks for the line.
#[derive(PartialEq, Eq, Debug)]
pub(crate) struct Fault {
    /// What is wrong.
    pub(crate) defect: Defect,
    /// The bytes at fault.
    pub(crate) span: Range<usize>,
}

impl Fault {
    /// A defect of the bytes in `span`.
    pub(crate) const fn new(defect: Defect, span: Range<usize>) -> Fault {
        Fault { defect, span }
    }
}

#[cfg(test)]
mod tests;
