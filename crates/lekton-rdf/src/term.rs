//! Terms read back from a dictionary, and the numbers that become terms.
//!
//! [`Dictionary::resolve`](crate::Dictionary::resolve) turns a [`TermId`](crate::TermId) into a
//! [`TermRef`](crate::TermRef), whose variants hold the views of this module. Each view borrows its text from the
//! dictionary and is cheap to copy.
//!
//! - [`IriStr`]: the text of an IRI.
//! - [`BlankRef`]: a blank node, which has an identity and no text.
//! - [`LiteralRef`]: a literal, with its lexical form, its datatype and, if it has one, its language tag.
//!
//! [`Integer`] goes the other way. It is what [`Document::integer`](crate::Document::integer) makes a literal of.
//!
//! ```
//! use lekton_rdf::{Document, LanguageTag, TermRef};
//!
//! let mut document = Document::new();
//! let greeting = document.lang_literal("hallo", LanguageTag::new("de")?)?;
//! if let Some(TermRef::Literal(literal)) = document.resolve(greeting) {
//!     assert_eq!(literal.lexical(), "hallo");
//!     assert!(literal.language().is_some_and(|tag| tag == "de"));
//! }
//! # Ok::<(), anyhow::Error>(())
//! ```

mod blank;
mod integer;
mod iri;
mod literal;

pub use crate::term::{blank::BlankRef, integer::Integer, iri::IriStr, literal::LiteralRef};
