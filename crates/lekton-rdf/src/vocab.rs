//! Constants for the terms of the vocabularies that RDF itself uses.
//!
//! Each constant is a [`TermId`](crate::TermId) that names the same IRI in every dictionary, a new one included. Such a
//! term needs no call to [`Dictionary::iri`](crate::Dictionary::iri), which returns the same id for the same text.
//!
//! Which terms are here can grow with a minor release. [`Dictionary::len`](crate::Dictionary::len) counts the terms of a
//! dictionary that are not here, so the same program can then get a smaller number.
//!
//! - [`rdf`]: the RDF vocabulary, with `rdf:type`, the list terms and the datatypes of RDF.
//! - [`rdfs`]: RDF Schema 1.1, with `rdfs:label` and the class and property terms.
//! - [`xsd`]: the XML Schema datatypes that RDF 1.1 Concepts section 5.1 calls suitable for RDF.
//!
//! ```
//! use lekton_rdf::{Dictionary, vocab};
//!
//! let mut dictionary = Dictionary::new();
//! assert_eq!(
//!     dictionary.iri("http://www.w3.org/1999/02/22-rdf-syntax-ns#type")?,
//!     vocab::rdf::TYPE
//! );
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! A constant can stand in a `match`.
//!
//! ```
//! use lekton_rdf::{TermId, vocab};
//!
//! fn heading(property: TermId) -> Option<&'static str> {
//!     match property {
//!         vocab::rdf::TYPE => Some("Class"),
//!         vocab::rdfs::LABEL | vocab::rdfs::COMMENT => Some("Description"),
//!         _ => None,
//!     }
//! }
//! assert_eq!(heading(vocab::rdf::TYPE), Some("Class"));
//! ```

pub mod rdf;
pub mod rdfs;
pub(crate) mod table;
pub mod xsd;
