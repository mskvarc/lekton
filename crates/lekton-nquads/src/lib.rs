//! Reads RDF 1.1 N-Quads and N-Triples, and says how to write them.
//!
//! The grammars are those of the W3C Recommendations RDF 1.1 N-Quads and RDF 1.1 N-Triples. [`parse`] reads a text into a
//! [`Document`], which holds the quads together with their terms.
//!
//! ```
//! use lekton_rdf::Pattern;
//!
//! let document = lekton_nquads::parse("<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> \"Alice\" <http://example.com/people> .")?;
//! assert_eq!(document.len(), 1);
//! for subject in document.subjects(Pattern::ANY) {
//!     println!("{}", subject.display(&document));
//! }
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! The examples name the crates. A program that depends on `lekton` writes `lekton::nquads` for `lekton_nquads` and
//! `lekton::rdf` for `lekton_rdf`, so `use lekton_rdf::Pattern;` reads `use lekton::rdf::Pattern;` there.
//!
//! # Reading
//!
//! - [`parse`]: a whole text into a [`Document`] of its own.
//! - [`parse_into`]: a whole text into a [`Dataset`] whose terms go into a [`Dictionary`] that other datasets share.
//! - [`statements`]: one [`Statement`] after the other, each with its place in the text.
//! - [`statements_in`]: the same for a text that continues a document, whose blank node labels are known.
//! - [`Options`]: the same four with another [`Syntax`], other [`Indexes`](lekton_rdf::Indexes) or fewer threads.
//!
//! Each call reads one document. A blank node label means the same node within a call and another node in another call,
//! as RDF 1.1 Concepts section 3.4 asks for. [`Document::merge`] joins two documents and keeps their nodes apart.
//!
//! The text is a `&str`, so a file is read with
//! [`std::fs::read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html) or a similar function, which also
//! checks that it is UTF-8. A file that does not fit into memory is read in parts with [`statements_in`], which passes the
//! labels of its blank nodes on. Lines, columns and spans then count from the start of each part. The terms of all parts have
//! to fit into one dictionary, and [`Dictionary`](lekton_rdf::Dictionary#capacity) says how much it holds.
//!
//! # N-Triples
//!
//! N-Quads is N-Triples with an optional graph name at the end of a statement. Every N-Triples text is therefore an N-Quads text
//! that says the same, and [`parse`] reads it. A program that must refuse graph names sets the [`Syntax`].
//!
//! ```
//! use lekton_nquads::{Options, ParseErrorKind, Syntax};
//!
//! let ntriples = Options::new().syntax(Syntax::NTriples);
//! assert!(ntriples.parse("_:a <http://example.com/b> _:c .").is_ok());
//!
//! let refused = ntriples
//!     .parse("_:a <http://example.com/b> _:c <http://example.com/graph> .")
//!     .err();
//! assert_eq!(
//!     refused.map(|error| error.kind()),
//!     Some(ParseErrorKind::GraphName)
//! );
//! ```
//!
//! # Writing
//!
//! A [`Document`] prints as N-Quads, so `document.to_string()` gives the text. One without named graphs prints as N-Triples. Each
//! line is spelled as canonical N-Quads prescribes, but the lines are not sorted. `lekton-canon` gives a text to compare or hash. A
//! dataset that shares its dictionary prints through [`Dataset::view`], and a single graph as N-Triples through
//! [`GraphView::display`].
//!
//! ```
//! let document = lekton_nquads::parse("<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> \"Alice\" <http://example.com/people> .")?;
//! assert_eq!(document.to_string(), "<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> \"Alice\" <http://example.com/people> .\n");
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! Blank nodes keep the labels of the file. [`TermId::display`](lekton_rdf::TermId::display) writes one node of the document with
//! its label, for example in a message to the author of the file, and [`Document::blank_scope`] has all labels.
//!
//! Printing hands over many small pieces, so a file is written through a [`BufWriter`].
//!
//! ```
//! use lekton_rdf::Document;
//! use std::{
//!     fs::File,
//!     io::{self, BufWriter, Write},
//!     path::Path,
//! };
//!
//! fn save(document: &Document, path: &Path) -> io::Result<()> {
//!     let mut file = BufWriter::new(File::create(path)?);
//!     write!(file, "{document}")?;
//!     file.flush()
//! }
//! ```
//!
//! # Errors
//!
//! Reading stops at the first mistake. A [`ParseError`] has a [`ParseErrorKind`], the place as a byte range and as a line
//! and a column, and a message with or without them. The triple terms, base directions and version lines of RDF 1.2 are
//! recognised and reported as [`Rdf12Syntax`](ParseErrorKind::Rdf12Syntax).
//!
//! # Features
//!
//! `std`, which is on by default, seeds the hash of each dictionary from the randomness of the operating system, where the
//! target has one, as [`Dictionary`](lekton_rdf::Dictionary#untrusted-input) says. It also lets [`parse`] and
//! [`parse_into`] read a text of 16 MiB or more with several threads, which end before the call returns. The result is the
//! same as with one thread, and the memory that reading needs grows with their number.
//! [`Options::max_threads`] limits them, also in a build where another crate turns `std` on. [`statements`] always reads
//! on the calling thread. Without `std` the crate needs only `alloc` and starts no thread.
//!
//! [`BufWriter`]: https://doc.rust-lang.org/std/io/struct.BufWriter.html
//! [`Dataset`]: lekton_rdf::Dataset
//! [`Dataset::view`]: lekton_rdf::Dataset::view
//! [`Dictionary`]: lekton_rdf::Dictionary
//! [`Document`]: lekton_rdf::Document
//! [`Document::blank_scope`]: lekton_rdf::Document::blank_scope
//! [`Document::merge`]: lekton_rdf::Document::merge
//! [`GraphView::display`]: lekton_rdf::GraphView::display
#![cfg_attr(doctest, doc = include_str!("../README.md"))]
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(any(feature = "std", test))]
extern crate std;

mod cursor;
mod enclosed;
mod error;
mod escape;
#[cfg(lekton_fuzzing)]
pub mod fuzzing;
mod grammar;
mod labels;
mod options;
#[cfg(feature = "std")]
mod parts;
mod read;
mod repetition;
mod statement;
mod syntax;
mod term;

pub use crate::{
    error::{ParseError, kind::ParseErrorKind},
    options::Options,
    read::{parse, parse_into},
    statement::{
        Statement,
        statements::{Statements, statements, statements_in},
    },
    syntax::Syntax,
};
