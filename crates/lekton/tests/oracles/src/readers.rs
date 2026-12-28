//! One text read by `lekton`, by the grammar of its standard and by another parser, which have to agree.

use crate::{
    grammar::{Format, Grammar, Object, Refusal, Statement},
    oracle::translate,
};
use lekton_nquads::{Options, ParseError, ParseErrorKind};
use lekton_rdf::{BlankScope, Dictionary, GraphName, LanguageTag, Quad, TermError, TermId, vocab::xsd};
use oxttl::{NQuadsParser, NTriplesParser, TurtleSyntaxError};
use std::{error::Error, fmt, io};

/// What reads a text.
#[derive(Debug, Clone)]
pub struct Readers {
    /// The grammar of N-Quads.
    n_quads: Grammar,
    /// The grammar of N-Triples.
    n_triples: Grammar,
}

/// Where the readers do not agree on a text.
#[derive(Debug)]
pub enum Disagreement {
    /// `lekton` reads a text that the grammar does not derive.
    OutsideTheGrammar(Refusal),
    /// `lekton` refuses a text that the grammar derives, and what it says against it is a matter of the grammar.
    InsideTheGrammar(ParseError),
    /// Only `lekton` reads the text.
    OnlyLekton(TurtleSyntaxError),
    /// Only the other parser reads the text.
    OnlyTheOtherParser(ParseError),
    /// The terminals of the grammar give other statements.
    OtherStatementsInTheGrammar,
    /// The other parser gives other statements.
    OtherStatementsInTheOtherParser,
    /// `lekton` refuses a term of a text that it reads.
    Term(TermError),
}

impl Readers {
    /// The readers with their grammars.
    ///
    /// # Errors
    ///
    /// The file of a grammar cannot be read.
    pub fn new() -> io::Result<Readers> {
        Ok(Readers {
            n_quads: Grammar::read(Format::NQuads)?,
            n_triples: Grammar::read(Format::NTriples)?,
        })
    }

    /// The grammar of a format.
    #[must_use]
    pub const fn grammar(&self, format: Format) -> &Grammar {
        match format {
            Format::NQuads => &self.n_quads,
            Format::NTriples => &self.n_triples,
        }
    }

    /// Reads a text with all three. The result is the number of its statements, or what `lekton` has against it.
    ///
    /// # Errors
    ///
    /// The readers do not agree.
    pub fn read(&self, text: &str, format: Format) -> Result<Result<usize, ParseErrorKind>, Disagreement> {
        let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
        let read = statements(text, format, &mut dictionary, &mut labels);
        compare_with_other_parser(text, format, read.as_deref(), &mut dictionary, &mut labels)?;
        match (read, self.grammar(format).statements(text)) {
            (Ok(read), Ok(statements)) => {
                let mut terms = Terms {
                    dictionary: &mut dictionary,
                    labels: &mut labels,
                };
                let expected: Option<Vec<Quad>> = statements.iter().map(|statement| terms.quad(statement)).collect::<Result<_, TermError>>()?;
                if expected.as_ref() == Some(&read) {
                    Ok(Ok(read.len()))
                } else {
                    Err(Disagreement::OtherStatementsInTheGrammar)
                }
            }
            (Ok(_), Err(refusal)) => Err(Disagreement::OutsideTheGrammar(refusal)),
            (Err(error), Ok(statements)) if !is_beyond_the_grammar(error.kind(), &statements) => Err(Disagreement::InsideTheGrammar(error)),
            (Err(error), Ok(_) | Err(_)) => Ok(Err(error.kind())),
        }
    }
}

/// Reads a text with `lekton` and with the other parser alone, which is fast enough for large files.
///
/// # Errors
///
/// The two do not agree.
pub fn read_with_other_parser(text: &str, format: Format) -> Result<Result<usize, ParseError>, Disagreement> {
    let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
    let read = statements(text, format, &mut dictionary, &mut labels);
    compare_with_other_parser(text, format, read.as_deref(), &mut dictionary, &mut labels)?;
    Ok(read.map(|quads| quads.len()))
}

/// The statements that `lekton` reads, in the order of the text.
fn statements(text: &str, format: Format, dictionary: &mut Dictionary, labels: &mut BlankScope) -> Result<Vec<Quad>, ParseError> {
    let options = Options::new().syntax(format.syntax());
    options
        .statements_in(text, dictionary, labels)
        .map(|statement| statement.map(|statement| statement.quad()))
        .collect()
}

/// The datatype that `lekton` refuses and RDF 1.1 allows, because RDF 1.2 reserves it for literals with a base direction.
const ONLY_IN_RDF_1_1: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString";

/// Checks that the other parser reads the same statements, or none if `lekton` refuses the text.
fn compare_with_other_parser(
    text: &str,
    format: Format,
    read: Result<&[Quad], &ParseError>,
    dictionary: &mut Dictionary,
    labels: &mut BlankScope,
) -> Result<(), Disagreement> {
    let expected: Result<Vec<oxrdf::Quad>, TurtleSyntaxError> = match format {
        Format::NQuads => NQuadsParser::new().for_slice(text).collect(),
        Format::NTriples => NTriplesParser::new()
            .for_slice(text)
            .map(|triple| triple.map(|triple| triple.in_graph(oxrdf::GraphName::DefaultGraph)))
            .collect(),
    };
    match (read, expected) {
        (Ok(read), Ok(expected)) if *read == translate(&expected, dictionary, labels)? => Ok(()),
        (Ok(_), Ok(_)) => Err(Disagreement::OtherStatementsInTheOtherParser),
        (Ok(_), Err(error)) => Err(Disagreement::OnlyLekton(error)),
        (Err(error), Ok(_)) if error.kind() != ParseErrorKind::ReservedDatatype || !text.contains(ONLY_IN_RDF_1_1) => {
            Err(Disagreement::OnlyTheOtherParser(error.clone()))
        }
        (Err(_), Ok(_) | Err(_)) => Ok(()),
    }
}

/// Whether what `lekton` has against a text is no matter of the grammar, which knows neither what an IRI and a language tag look
/// like nor which number has a character.
fn is_beyond_the_grammar(kind: ParseErrorKind, statements: &[Statement]) -> bool {
    match kind {
        ParseErrorKind::InvalidIri | ParseErrorKind::InvalidLanguageTag | ParseErrorKind::ReservedDatatype => true,
        ParseErrorKind::InvalidEscape => statements.contains(&Statement::NoCharacter),
        ParseErrorKind::UnexpectedToken
        | ParseErrorKind::Unterminated
        | ParseErrorKind::MissingDot
        | ParseErrorKind::InvalidBlankLabel
        | ParseErrorKind::InvalidPosition
        | ParseErrorKind::InvalidTerm
        | ParseErrorKind::GraphName
        | ParseErrorKind::Rdf12Syntax
        | ParseErrorKind::UnknownTerm
        | ParseErrorKind::Capacity
        | _ => false,
    }
}

/// Where the terms of the grammar go.
struct Terms<'a> {
    /// The terms.
    dictionary: &'a mut Dictionary,
    /// The labels of the blank nodes.
    labels: &'a mut BlankScope,
}

impl Terms<'_> {
    /// The id of a term.
    fn id(&mut self, term: &Object) -> Result<TermId, TermError> {
        match term {
            Object::Iri(iri) => self.dictionary.iri(iri),
            Object::Blank(label) => self.dictionary.blank(self.labels, label),
            Object::Literal { lexical, tag: Some(tag), .. } => self.dictionary.lang_literal(lexical, LanguageTag::new(tag)?),
            Object::Literal {
                lexical,
                datatype: Some(datatype),
                tag: None,
            } => {
                let datatype = self.dictionary.iri(datatype)?;
                self.dictionary.literal(lexical, datatype)
            }
            Object::Literal {
                lexical,
                datatype: None,
                tag: None,
            } => self.dictionary.literal(lexical, xsd::STRING),
        }
    }

    /// The quad of a statement, or `None` if one of its escapes names no character.
    fn quad(&mut self, statement: &Statement) -> Result<Option<Quad>, TermError> {
        let Statement::Terms(terms) = statement else {
            return Ok(None);
        };
        let ids = terms.iter().map(|term| self.id(term)).collect::<Result<Vec<TermId>, TermError>>()?;
        Ok(match ids.as_slice() {
            [subject, predicate, object] => Some(Quad::new(*subject, *predicate, *object, GraphName::Default)?),
            [subject, predicate, object, graph] => Some(Quad::new(*subject, *predicate, *object, GraphName::Named(*graph))?),
            _ => None,
        })
    }
}

impl From<TermError> for Disagreement {
    fn from(error: TermError) -> Disagreement {
        Disagreement::Term(error)
    }
}

impl fmt::Display for Disagreement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Disagreement::OutsideTheGrammar(refusal) => write!(f, "lekton reads what the grammar does not derive, because {refusal}"),
            Disagreement::InsideTheGrammar(error) => write!(f, "lekton refuses what the grammar derives, {error}"),
            Disagreement::OnlyLekton(error) => write!(f, "only lekton reads the text, and the other parser says {error}"),
            Disagreement::OnlyTheOtherParser(error) => write!(f, "only the other parser reads the text, {error}"),
            Disagreement::OtherStatementsInTheGrammar => f.write_str("the grammar gives other statements"),
            Disagreement::OtherStatementsInTheOtherParser => f.write_str("the other parser gives other statements"),
            Disagreement::Term(error) => write!(f, "lekton refuses a term that it has read, {error}"),
        }
    }
}

impl Error for Disagreement {}
