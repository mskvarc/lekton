//! The RDF Schema 1.1 vocabulary.

use crate::vocabulary::{Term, Vocabulary};

/// The RDF Schema 1.1 vocabulary.
pub(crate) static RDFS: Vocabulary = Vocabulary {
    title: "The RDF Schema 1.1 vocabulary",
    prefix: "rdfs",
    namespace: "http://www.w3.org/2000/01/rdf-schema#",
    example: EXAMPLE,
    terms: &[
        Term::new(22, "LABEL", "label", "the property that gives a resource a readable name"),
        Term::new(23, "COMMENT", "comment", "the property that gives a resource a description"),
        Term::new(24, "SEE_ALSO", "seeAlso", "the property that relates a resource to further information"),
        Term::new(
            25,
            "IS_DEFINED_BY",
            "isDefinedBy",
            "the property that relates a resource to the one that defines it",
        ),
        Term::new(26, "RESOURCE", "Resource", "the class of everything"),
        Term::new(27, "CLASS", "Class", "the class of classes"),
        Term::new(28, "LITERAL", "Literal", "the class of literals"),
        Term::new(29, "DATATYPE", "Datatype", "the class of datatypes"),
        Term::new(30, "SUB_CLASS_OF", "subClassOf", "the property that relates a class to a wider class"),
        Term::new(
            31,
            "SUB_PROPERTY_OF",
            "subPropertyOf",
            "the property that relates a property to a wider property",
        ),
        Term::new(32, "DOMAIN", "domain", "the property that gives the class of the subjects of a property"),
        Term::new(33, "RANGE", "range", "the property that gives the class of the objects of a property"),
        Term::new(34, "CONTAINER", "Container", "the class of containers"),
        Term::new(
            35,
            "CONTAINER_MEMBERSHIP_PROPERTY",
            "ContainerMembershipProperty",
            "the class of the properties `rdf:_1`, `rdf:_2` and so on",
        ),
        Term::new(36, "MEMBER", "member", "the property that relates a container to any of its members"),
    ],
};

/// The example in the documentation of the module.
const EXAMPLE: &str = r#"use lekton_rdf::{Document, vocab};

let mut document = Document::new();
let alice = document.iri("http://example.com/alice")?;
let label = document.string("Alice")?;
document.add(alice, vocab::rdfs::LABEL, label)?;
# Ok::<(), anyhow::Error>(())"#;
