//! The RDF vocabulary, whose namespace is `http://www.w3.org/1999/02/22-rdf-syntax-ns#`.
//!
//! ```
//! use lekton_rdf::{Document, vocab};
//!
//! let mut document = Document::new();
//! let alice = document.iri("http://example.com/alice")?;
//! let person = document.iri("http://xmlns.com/foaf/0.1/Person")?;
//! document.add(alice, vocab::rdf::TYPE, person)?;
//! # Ok::<(), anyhow::Error>(())
//! ```

use crate::TermId;

/// `rdf:type`, the property that relates a resource to its class.
pub const TYPE: TermId = TermId::vocabulary(0);
/// `rdf:Property`, the class of properties.
pub const PROPERTY: TermId = TermId::vocabulary(1);
/// `rdf:first`, the property that relates a list to its first item.
pub const FIRST: TermId = TermId::vocabulary(2);
/// `rdf:rest`, the property that relates a list to the list after its first item.
pub const REST: TermId = TermId::vocabulary(3);
/// `rdf:nil`, the empty list.
pub const NIL: TermId = TermId::vocabulary(4);
/// `rdf:List`, the class of lists.
pub const LIST: TermId = TermId::vocabulary(5);
/// `rdf:langString`, the datatype of every literal that has a language tag.
pub const LANG_STRING: TermId = TermId::vocabulary(6);
/// `rdf:HTML`, the datatype of HTML fragments.
pub const HTML: TermId = TermId::vocabulary(7);
/// `rdf:XMLLiteral`, the datatype of XML fragments.
pub const XML_LITERAL: TermId = TermId::vocabulary(8);
/// `rdf:JSON`, the datatype of JSON values, which JSON-LD 1.1 defines.
pub const JSON: TermId = TermId::vocabulary(9);
/// `rdf:PlainLiteral`, the class of plain literals in OWL and RIF.
pub const PLAIN_LITERAL: TermId = TermId::vocabulary(10);
/// `rdf:value`, the property that relates a structured value to its main part.
pub const VALUE: TermId = TermId::vocabulary(11);
/// `rdf:direction`, the property that JSON-LD 1.1 uses for the base direction of a text.
pub const DIRECTION: TermId = TermId::vocabulary(12);
/// `rdf:language`, the property that JSON-LD 1.1 uses for the language of a text with a base direction.
pub const LANGUAGE: TermId = TermId::vocabulary(13);
/// `rdf:CompoundLiteral`, the class that JSON-LD 1.1 uses for a text with a base direction.
pub const COMPOUND_LITERAL: TermId = TermId::vocabulary(14);
/// `rdf:Alt`, the class of containers of alternatives.
pub const ALT: TermId = TermId::vocabulary(15);
/// `rdf:Bag`, the class of unordered containers.
pub const BAG: TermId = TermId::vocabulary(16);
/// `rdf:Seq`, the class of ordered containers.
pub const SEQ: TermId = TermId::vocabulary(17);
/// `rdf:Statement`, the class of reified statements.
pub const STATEMENT: TermId = TermId::vocabulary(18);
/// `rdf:subject`, the property that relates a reified statement to its subject.
pub const SUBJECT: TermId = TermId::vocabulary(19);
/// `rdf:predicate`, the property that relates a reified statement to its predicate.
pub const PREDICATE: TermId = TermId::vocabulary(20);
/// `rdf:object`, the property that relates a reified statement to its object.
pub const OBJECT: TermId = TermId::vocabulary(21);
