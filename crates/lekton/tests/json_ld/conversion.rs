//! JSON-LD to a [`Document`], with the quads that the processor makes of it.

use anyhow::bail;
use jsonld::{
    BlankIdBuf,
    FsLoader,
    IriBuf,
    JsonLdProcessor,
    Loader,
    Options,
    RemoteDocumentReference,
    ToRdf,
    ToRdfError,
    ValidId,
    rdf::{self, Value},
    rdfx::{GeneralizedQuad, Literal, LiteralType, generator::Blank},
};
use lekton::rdf::{Document, GraphName, LanguageTag, Quad, TermError, TermId};
use pollster::block_on;

/// Why the processor refuses a document.
pub(crate) type Refusal = ToRdfError<<FsLoader as Loader>::Error>;

/// Lets the processor expand a document, with the files that `loader` can read. The labels of the blank nodes come from `blanks`.
pub(crate) fn expand(input: &RemoteDocumentReference, blanks: Blank, loader: &FsLoader, options: Options) -> Result<ToRdf<(), Blank>, Refusal> {
    block_on(input.to_rdf_full((), blanks, loader, options, ()))
}

/// The quads of an expanded document.
pub(crate) fn to_document(expanded: &mut ToRdf<(), Blank>) -> anyhow::Result<Document> {
    let mut document = Document::new();
    for quad in expanded.cloned_quads() {
        let quad = translate(&mut document, &quad)?;
        document.insert(quad)?;
    }
    Ok(document)
}

/// A quad of the processor with its terms in `document`.
fn translate(document: &mut Document, quad: &rdf::Quad<IriBuf, BlankIdBuf, Literal>) -> anyhow::Result<Quad> {
    let GeneralizedQuad(subject, predicate, object, graph) = quad;
    let subject = node(document, subject)?;
    let predicate = node(document, predicate)?;
    let object = match object {
        Value::Id(id) => node(document, id)?,
        Value::Literal(value) => literal(document, value)?,
    };
    let graph = match graph {
        Some(name) => GraphName::Named(node(document, name)?),
        None => GraphName::Default,
    };
    Ok(Quad::new(subject, predicate, object, graph)?)
}

/// The id of an IRI or a blank node.
fn node(document: &mut Document, id: &ValidId) -> Result<TermId, TermError> {
    match id {
        ValidId::Iri(iri) => document.iri(iri.as_str()),
        ValidId::Blank(blank) => document.blank(blank.suffix()),
    }
}

/// The id of a literal.
fn literal(document: &mut Document, literal: &Literal) -> anyhow::Result<TermId> {
    Ok(match literal.as_type() {
        LiteralType::Any(datatype) => {
            let datatype = document.iri(datatype.as_iri().as_str())?;
            document.literal(literal.as_str(), datatype)?
        }
        LiteralType::LangString(tag) => document.lang_literal(literal.as_str(), LanguageTag::new(tag.as_str())?)?,
        LiteralType::DirLangString { .. } => bail!("RDF 1.1 has no literal with a base direction"),
    })
}
