//! The RDF vocabulary.

use crate::vocabulary::{Term, Vocabulary};

/// The RDF vocabulary.
pub(crate) static RDF: Vocabulary = Vocabulary {
    title: "The RDF vocabulary",
    prefix: "rdf",
    namespace: "http://www.w3.org/1999/02/22-rdf-syntax-ns#",
    example: EXAMPLE,
    terms: &[
        Term::new(0, "TYPE", "type", "the property that relates a resource to its class"),
        Term::new(1, "PROPERTY", "Property", "the class of properties"),
        Term::new(2, "FIRST", "first", "the property that relates a list to its first item"),
        Term::new(3, "REST", "rest", "the property that relates a list to the list after its first item"),
        Term::new(4, "NIL", "nil", "the empty list"),
        Term::new(5, "LIST", "List", "the class of lists"),
        Term::new(6, "LANG_STRING", "langString", "the datatype of every literal that has a language tag"),
        Term::new(7, "HTML", "HTML", "the datatype of HTML fragments"),
        Term::new(8, "XML_LITERAL", "XMLLiteral", "the datatype of XML fragments"),
        Term::new(9, "JSON", "JSON", "the datatype of JSON values, which JSON-LD 1.1 defines"),
        Term::new(10, "PLAIN_LITERAL", "PlainLiteral", "the class of plain literals in OWL and RIF"),
        Term::new(11, "VALUE", "value", "the property that relates a structured value to its main part"),
        Term::new(
            12,
            "DIRECTION",
            "direction",
            "the property that JSON-LD 1.1 uses for the base direction of a text",
        ),
        Term::new(
            13,
            "LANGUAGE",
            "language",
            "the property that JSON-LD 1.1 uses for the language of a text with a base direction",
        ),
        Term::new(
            14,
            "COMPOUND_LITERAL",
            "CompoundLiteral",
            "the class that JSON-LD 1.1 uses for a text with a base direction",
        ),
        Term::new(15, "ALT", "Alt", "the class of containers of alternatives"),
        Term::new(16, "BAG", "Bag", "the class of unordered containers"),
        Term::new(17, "SEQ", "Seq", "the class of ordered containers"),
        Term::new(18, "STATEMENT", "Statement", "the class of reified statements"),
        Term::new(19, "SUBJECT", "subject", "the property that relates a reified statement to its subject"),
        Term::new(20, "PREDICATE", "predicate", "the property that relates a reified statement to its predicate"),
        Term::new(21, "OBJECT", "object", "the property that relates a reified statement to its object"),
    ],
};

/// The example in the documentation of the module.
const EXAMPLE: &str = r#"use lekton_rdf::{Document, vocab};

let mut document = Document::new();
let alice = document.iri("http://example.com/alice")?;
let person = document.iri("http://xmlns.com/foaf/0.1/Person")?;
document.add(alice, vocab::rdf::TYPE, person)?;
# Ok::<(), anyhow::Error>(())"#;
