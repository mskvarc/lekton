//! RDF 1.1 terms, datasets, isomorphism and the N-Quads writer.
//!
//! The model is that of RDF 1.1 Concepts. A [`Document`] holds the statements of an RDF dataset together with their
//! terms. Each term has a [`TermId`], a small handle that stands for it in statements, patterns and results.
//!
//! ```
//! use lekton_rdf::{Document, Pattern};
//!
//! let mut document = Document::new();
//! let alice = document.iri("http://example.com/alice")?;
//! let name = document.iri("http://xmlns.com/foaf/0.1/name")?;
//! let text = document.string("Alice")?;
//! document.add(alice, name, text)?;
//!
//! for value in document.objects(Pattern::ANY.subject(alice).predicate(name)) {
//!     println!("{}", value.display(&document));
//! }
//! print!("{document}");
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! Text is read by `lekton-nquads`, which returns a [`Document`].
//!
//! The examples name this crate `lekton_rdf`. A program that depends on `lekton` writes `lekton::rdf` for it, so
//! `use lekton_rdf::Document;` reads `use lekton::rdf::Document;` there.
//!
//! # Terms and ids
//!
//! A [`Dictionary`] gives each term its id. Equal terms have equal ids, so comparing terms, joining on them and using
//! them as keys never looks at text. [`TermId::display`] writes a term, and [`Document::resolve`] gives it back as a
//! [`TermRef`] to look at.
//!
//! ```
//! use lekton_rdf::{Document, TermRef};
//!
//! let mut document = Document::new();
//! let name = document.string("Alice")?;
//! if let Some(TermRef::Literal(literal)) = document.resolve(name) {
//!     println!("the text is {}", literal.lexical());
//! }
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! [`Document::iri`] adds a term that is not there yet, and so do [`Document::string`] for a text, [`Document::integer`] and
//! [`Document::double`] for a number and [`Document::literal`] for a literal of any datatype. To ask a document for
//! something, [`Document::get_iri`] finds the id without changing the document.
//!
//! An id belongs to one dictionary, as an index belongs to one `Vec`. The constants in [`vocab`] are valid in all of them. An
//! id that is used with another dictionary names no term there, with rare exceptions that [`TermId`] describes. A term that
//! moves to another dictionary, by [`Dictionary::merge`] or [`Document::compact`], gets a new id, which a [`Remap`] gives.
//!
//! [`Document::extract`] makes a new document of some quads, such as one graph or the result of a query.
//!
//! The terms of removed quads stay in a document. [`Document::compact`] returns a new document without them, together with
//! the new id of each term, and leaves the old one as it is.
//!
//! # Statements
//!
//! [`Document::add`] adds a statement of three terms to the default graph, and [`Document::add_to_graph`] one to a named graph.
//! A [`Triple`] is such a statement by itself, and a [`Quad`] is one together with its graph. [`Document::insert`] adds
//! either. Where a quad is taken, a triple means the statement of the default graph. Their constructors check that each
//! position holds a kind of term that RDF allows there, and nothing later has to check it again. A [`Dataset`] is a set
//! of quads. A [`Pattern`] selects some of them, and a [`GraphView`] is one graph. A [`GraphName`] says which graph is meant,
//! the default graph or a named one.
//!
//! # Blank nodes
//!
//! [`Document::blank`] gives the node of a label, and [`Document::fresh_blank`] a new node without one.
//!
//! A blank node label means something only within its document. A [`BlankScope`] holds the labels of one document, so
//! the same label in two documents names two nodes. [`Document::merge`] keeps them apart. Whether two documents say the
//! same although their labels differ is answered by [`iso`].
//!
//! A document writes its blank nodes with the labels of the file. If they are given the document, [`Quad::display`] does so
//! for one quad, [`TermId::display`] for one term, for example in a message to the author of the file, and [`Dataset::view`] for
//! quads that were collected into a dataset. With a dictionary alone, which has no labels, all of them write labels of their
//! own. The texts of two documents do not belong into one file, because their nodes can have the same labels.
//! [`Document::merge`] joins the documents first.
//!
//! # Many datasets, one dictionary
//!
//! A [`Document`] is one dictionary and one dataset. A program that holds many small datasets with the same terms can
//! share one [`Dictionary`] between [`Dataset`]s instead. [`Dataset::view`] pairs a dataset with its dictionary for
//! writing, comparing and canonicalizing. The result is a [`DatasetView`], and `&document` converts into one. Code that
//! fills a [`Document`] serves here too, because [`Document::take_dataset`] gives the quads and leaves the terms, and
//! [`Document::into_parts`] gives the terms at the end.
//!
//! Every type is `Send` and `Sync`, so a document can be read from many threads.
//!
//! # Errors
//!
//! Each error is beside what returns it.
//!
//! - [`TermError`] and [`TermErrorKind`]: a term is not valid or not known, or the dictionary is full.
//! - [`PositionError`] and [`Position`]: a term stands in a position of a statement that RDF does not allow it in.
//! - [`IsoError`](iso::IsoError) and [`IsoErrorKind`](iso::IsoErrorKind): two datasets could not be compared.
//!
//! Each error displays as a sentence that says what is wrong and what is allowed. A program that reacts to an error
//! matches on its kind, whose enum is non-exhaustive because later versions can tell more cases apart. A [`PositionError`]
//! has no kind, because its position and the kind of term found there say everything. It converts into a [`TermError`], so
//! `?` works for both in a function that returns the latter, and [`TermError::position_error`] gives it back.
//!
//! ```
//! use lekton_rdf::{Document, TermErrorKind};
//!
//! let mut document = Document::new();
//! match document.iri("http://example.com/a b") {
//!     Ok(id) => println!("added {}", id.display(&document)),
//!     Err(error) if error.kind() == TermErrorKind::InvalidIri => println!("fix the IRI: {error}"),
//!     Err(error) => return Err(error.into()),
//! }
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! # Modules
//!
//! - [`term`]: the views that a resolved term consists of.
//! - [`vocab`]: constants for the terms of RDF, RDF Schema and the XML Schema datatypes, such as `vocab::rdf::TYPE`.
//! - [`iso`]: isomorphism of datasets and its budget.
//! - [`iter`]: the iterators that methods return.
//! - [`display`]: the types that write terms, statements and graphs.
//!
//! The macros [`triple!`] and [`quad!`] write a statement in the source as N-Triples and N-Quads do, which suits tests and small
//! documents.
//!
//! ```
//! use lekton_rdf::{Document, triple};
//!
//! let mut document = Document::new();
//! let name = triple!(&mut document; <"http://example.com/alice"> <"http://xmlns.com/foaf/0.1/name"> "Alice")?;
//! document.insert(name)?;
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! # Features
//!
//! `std`, which is on by default, seeds the hash of each dictionary from the randomness of the operating system, where the
//! target has one, and gives each dictionary ids of its own. Without it the crate needs only `alloc`, the seed is fixed and the
//! ids of all dictionaries start alike. [`Dictionary`] says what that means for untrusted input, and [`TermId`] what it means for
//! an id that is used with another dictionary.
#![cfg_attr(doctest, doc = include_str!("../README.md"))]
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(any(feature = "std", test))]
extern crate std;

#[doc(hidden)]
pub mod __private;
mod dataset;
mod dictionary;
pub mod display;
mod document;
mod error;
mod id;
pub mod iso;
pub mod iter;
mod language;
mod macros;
mod pattern;
mod statement;
pub mod term;
mod term_ref;
pub mod vocab;

pub use crate::{
    dataset::{Dataset, graph_view::GraphView, indexes::Indexes, view::DatasetView},
    dictionary::{Dictionary, blank_scope::BlankScope, remap::Remap},
    document::Document,
    error::{
        position::{Position, PositionError},
        term::{TermError, TermErrorKind},
    },
    id::{TermId, TermKind},
    language::LanguageTag,
    pattern::{
        Pattern,
        slot::{GraphSlot, Slot},
    },
    statement::{graph_name::GraphName, quad::Quad, triple::Triple},
    term_ref::TermRef,
};
