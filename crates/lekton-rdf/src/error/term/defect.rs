//! What can be wrong with a term.

use crate::{PositionError, TermId};
use alloc::boxed::Box;
use core::fmt;
use endonym::tag::MAX_LENGTH;

/// The number of characters of a refused text that a message shows at most.
const SHOWN_CHARACTERS: usize = 100;

/// What is wrong with a term or a statement.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Defect {
    /// A text breaks the grammar.
    Text {
        /// What the text was given as.
        grammar: Grammar,
        /// The text.
        input: Box<str>,
        /// Where the first part starts that does not fit, or the length of a text that ends too early.
        offset: usize,
    },
    /// A language tag has more than [`MAX_LENGTH`] bytes.
    LongLanguageTag(Box<str>),
    /// This datatype of a literal without a language tag is one that needs more than a lexical form.
    ReservedDatatype(TermId),
    /// This datatype is not an IRI.
    NotADatatype(TermId),
    /// The dictionary does not have this term.
    Unknown(TermId),
    /// The dictionary is full.
    Capacity,
    /// A term stands in a position that RDF does not allow it in.
    Position(PositionError),
}

/// What a text that makes a term has to be.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Grammar {
    /// An IRI. The text has a scheme, or something in the place of one.
    Iri,
    /// An IRI, and the text has no scheme.
    IriScheme,
    /// A blank node label.
    BlankLabel,
    /// A well-formed language tag.
    LanguageTag,
}

impl Grammar {
    /// What surrounds the text in N-Quads and is not a part of it, if `input` was given with it.
    fn notation_in(self, input: &str) -> Option<&'static str> {
        let (start, notation) = match self {
            Grammar::Iri | Grammar::IriScheme => ("<", "angle brackets"),
            Grammar::BlankLabel => ("_:", "the \"_:\" in front"),
            Grammar::LanguageTag => ("@", "the \"@\" in front"),
        };
        input.starts_with(start).then_some(notation)
    }

    /// Writes what is wrong with `input`, whose part at `offset` does not fit.
    fn write_mistake(self, input: &str, offset: usize, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_start(input, f)?;
        let expected = match self {
            Grammar::Iri | Grammar::IriScheme => "a valid IRI",
            Grammar::BlankLabel => "a blank node label",
            Grammar::LanguageTag => "a well-formed language tag",
        };
        if let Some(notation) = self.notation_in(input) {
            write!(f, " is not {expected}, which is given without {notation}")
        } else if self == Grammar::IriScheme {
            f.write_str(" has no scheme, which every IRI begins with")
        } else if offset < input.len() {
            write!(f, " is not {expected}, what starts at byte {offset} of it does not fit")
        } else {
            write!(f, " is not {expected}, it ends too early")
        }
    }
}

impl fmt::Display for Defect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Defect::Text { grammar, input, offset } => grammar.write_mistake(input, *offset, f),
            Defect::LongLanguageTag(input) => {
                write_start(input, f)?;
                write!(f, " has {} bytes, and a language tag has at most {MAX_LENGTH}", input.len())
            }
            Defect::ReservedDatatype(_) => f.write_str("the datatype is reserved for literals that have a language tag"),
            Defect::NotADatatype(term) => write!(f, "a datatype is an IRI, and {} was given", term.kind().with_article()),
            Defect::Unknown(term) => write!(
                f,
                "{} is not in the dictionary, so its id comes from another document or dictionary, whose terms `merge` takes over",
                term.kind().with_article()
            ),
            Defect::Capacity => f.write_str("the dictionary has no room for another term"),
            Defect::Position(error) => fmt::Display::fmt(error, f),
        }
    }
}

/// Writes a text in quotes, or its start if it is long.
fn write_start(text: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let cut = text.char_indices().nth(SHOWN_CHARACTERS);
    match cut.and_then(|(end, _)| text.split_at_checked(end)) {
        Some((start, _)) => write!(f, "{start:?}..."),
        None => write!(f, "{text:?}"),
    }
}
