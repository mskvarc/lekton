//! Statements over few terms, so that random ones share many of them.

use lekton_rdf::{Document, GraphName, Quad, TermId, vocab::rdf};

/// The datatype of half of the literals, which is not built in.
const DATATYPE: &str = "http://example.com/datatype";

/// A term of a random dataset. The numbers are names.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Term {
    /// A blank node.
    Blank(u8),
    /// An IRI that is not built in.
    Iri(u8),
    /// A literal.
    Literal(u8),
}

/// A statement of a random dataset.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Statement {
    /// The subject.
    subject: Term,
    /// The predicate, which is one of two.
    predicate: TermId,
    /// The object.
    object: Term,
    /// The graph name, or `None` for the default graph.
    graph: Option<Term>,
}

impl Statement {
    /// The statement that three bytes name. Its blank nodes have names below `nodes`.
    #[must_use]
    pub const fn read([subject, object, rest]: [u8; 3], nodes: u8) -> Statement {
        Statement {
            subject: node(subject, nodes),
            predicate: if rest & 0x80 == 0 { rdf::FIRST } else { rdf::REST },
            object: if rest & 0x40 == 0 { node(object, nodes) } else { Term::Literal(object % 8) },
            graph: match rest & 0x3F {
                0..0x20 => None,
                name => Some(node(name, nodes)),
            },
        }
    }

    /// The same statement over blank nodes with other names.
    #[must_use]
    pub fn rename(self, rename: impl Fn(u8) -> u8) -> Statement {
        let rename = |term| match term {
            Term::Blank(name) => Term::Blank(rename(name)),
            Term::Iri(_) | Term::Literal(_) => term,
        };
        Statement {
            subject: rename(self.subject),
            object: rename(self.object),
            graph: self.graph.map(rename),
            ..self
        }
    }

    /// The names of its blank nodes.
    pub fn nodes(self) -> impl Iterator<Item = u8> {
        [Some(self.subject), Some(self.object), self.graph]
            .into_iter()
            .flatten()
            .filter_map(|term| match term {
                Term::Blank(name) => Some(name),
                Term::Iri(_) | Term::Literal(_) => None,
            })
    }

    /// The statement in the terms of a document, which gets the ones that it does not have. `nodes` gives the blank nodes.
    pub fn quad(self, document: &mut Document, nodes: impl Fn(u8) -> Option<TermId>) -> Option<Quad> {
        let mut id = |term| match term {
            Term::Blank(name) => nodes(name),
            Term::Iri(number) => document.iri(&format!("http://example.com/{number}")).ok(),
            Term::Literal(number) => {
                let datatype = if number < 4 { rdf::HTML } else { document.iri(DATATYPE).ok()? };
                document.literal(&(number % 4).to_string(), datatype).ok()
            }
        };
        let (subject, object) = (id(self.subject)?, id(self.object)?);
        let graph = match self.graph {
            Some(name) => GraphName::Named(id(name)?),
            None => GraphName::Default,
        };
        Quad::new(subject, self.predicate, object, graph).ok()
    }
}

/// The blank node of a byte, or an IRI for one byte in eight.
const fn node(byte: u8, nodes: u8) -> Term {
    match byte.checked_rem(nodes) {
        Some(name) if byte < 0xE0 => Term::Blank(name),
        Some(_) | None => Term::Iri(byte % 2),
    }
}
