//! What a parser that is no part of `lekton` reads, in terms of `lekton`.

use lekton_rdf::{BlankScope, Dictionary, GraphName, LanguageTag, Quad, TermError, TermId};
use oxrdf::{Literal, NamedOrBlankNode, Term};

/// Turns quads of the other parser into quads whose terms are in `dictionary`.
///
/// Equal terms of one dictionary have equal ids. A text that `lekton` read into the same dictionary, with its labels in
/// `labels`, therefore has equal quads exactly if both parsers read the same.
///
/// # Errors
///
/// `lekton-rdf` refuses a term or its position.
pub fn translate(quads: &[oxrdf::Quad], dictionary: &mut Dictionary, labels: &mut BlankScope) -> Result<Vec<Quad>, TermError> {
    let mut terms = Terms { dictionary, labels };
    quads.iter().map(|quad| terms.quad(quad)).collect()
}

/// Where the terms go.
struct Terms<'a> {
    /// The terms.
    dictionary: &'a mut Dictionary,
    /// The labels of the blank nodes.
    labels: &'a mut BlankScope,
}

impl Terms<'_> {
    /// The id of an IRI or a blank node.
    fn node(&mut self, node: &NamedOrBlankNode) -> Result<TermId, TermError> {
        match node {
            NamedOrBlankNode::NamedNode(iri) => self.dictionary.iri(iri.as_str()),
            NamedOrBlankNode::BlankNode(blank) => self.dictionary.blank(self.labels, blank.as_str()),
        }
    }

    /// The id of a literal.
    fn literal(&mut self, literal: &Literal) -> Result<TermId, TermError> {
        if let Some(tag) = literal.language() {
            return self.dictionary.lang_literal(literal.value(), LanguageTag::new(tag)?);
        }
        let datatype = self.dictionary.iri(literal.datatype().as_str())?;
        self.dictionary.literal(literal.value(), datatype)
    }

    /// The quad with the ids of its terms.
    fn quad(&mut self, quad: &oxrdf::Quad) -> Result<Quad, TermError> {
        let subject = self.node(&quad.subject)?;
        let predicate = self.dictionary.iri(quad.predicate.as_str())?;
        let object = match &quad.object {
            Term::NamedNode(iri) => self.dictionary.iri(iri.as_str())?,
            Term::BlankNode(blank) => self.dictionary.blank(self.labels, blank.as_str())?,
            Term::Literal(literal) => self.literal(literal)?,
        };
        let graph = match &quad.graph_name {
            oxrdf::GraphName::NamedNode(iri) => GraphName::Named(self.dictionary.iri(iri.as_str())?),
            oxrdf::GraphName::BlankNode(blank) => GraphName::Named(self.dictionary.blank(self.labels, blank.as_str())?),
            oxrdf::GraphName::DefaultGraph => GraphName::Default,
        };
        Ok(Quad::new(subject, predicate, object, graph)?)
    }
}
