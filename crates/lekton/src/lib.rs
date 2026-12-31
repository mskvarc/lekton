//! RDF 1.1 for Rust.
//!
//! `lekton` reads RDF, answers questions about it, compares and canonicalizes it, and writes it. It follows RDF 1.1
//! Concepts, RDF 1.1 N-Triples, RDF 1.1 N-Quads and RDF Dataset Canonicalization (RDFC-1.0).
//!
//! ```
//! # #[cfg(feature = "nquads")] {
//! use lekton::{nquads, rdf::Pattern};
//!
//! let document = nquads::parse(
//!     r#"
//! <http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alice" .
//! <http://example.com/alice> <http://xmlns.com/foaf/0.1/knows> <http://example.com/bob> .
//! "#,
//! )?;
//!
//! if let Some(alice) = document.get_iri("http://example.com/alice") {
//!     for quad in document.scan(Pattern::ANY.subject(alice)) {
//!         println!("{}", quad.display(&document));
//!     }
//! }
//! # }
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! # Where to start
//!
//! - to read a text of N-Quads or N-Triples: `nquads::parse`
//! - to report a syntax error with its place: `line`, `column` and `message` of `nquads::ParseError`
//! - to add statements: [`Document::add`](rdf::Document::add), and [`Document::add_to_graph`](rdf::Document::add_to_graph) for a
//!   named graph
//! - to write statements in the source, as a test does: [`triple!`](rdf::triple!) and [`quad!`](rdf::quad!)
//! - to find quads: [`Document::scan`](rdf::Document::scan), [`subjects`](rdf::Document::subjects) and
//!   [`objects`](rdf::Document::objects)
//! - to count the triples of each graph: [`Document::graphs`](rdf::Document::graphs)
//! - to remove by pattern: [`Document::remove_matching`](rdf::Document::remove_matching)
//! - to compare two documents: [`rdf::iso::isomorphic`]
//! - to canonicalize and hash: `canon::canonicalize` and `Canonical::hash`
//! - to write: `print!("{document}")`, or [`Quad::display`](rdf::Quad::display) for one statement
//! - to join two documents: [`Document::merge`](rdf::Document::merge)
//!
//! The [example programs](https://github.com/mskvarc/lekton/tree/main/crates/lekton/examples) answer questions that need
//! several of them, and point out a mistake that is easy to make.
//!
//! # Imports
//!
//! The types are in [`rdf`], and nothing but the modules is at the root. This line serves most programs.
//!
//! ```
//! use lekton::rdf::{Document, Pattern, vocab};
//!
//! let mut document = Document::new();
//! let person = document.iri("http://xmlns.com/foaf/0.1/Person")?;
//! document.add(person, vocab::rdf::TYPE, vocab::rdfs::CLASS)?;
//!
//! let classes = Pattern::ANY.object(vocab::rdfs::CLASS);
//! assert_eq!(document.subjects(classes).count(), 1);
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! The pages of the modules name the crates behind them in their examples. Here `lekton_rdf` is `lekton::rdf`,
//! `lekton_nquads` is `lekton::nquads` and `lekton_canon` is `lekton::canon`, so
//! `use lekton_rdf::Document;` reads `use lekton::rdf::Document;`.
//!
//! These lines cover the rest.
//!
//! - to read N-Quads and query them: `use lekton::{nquads, rdf::Pattern};`
//! - to look at the terms themselves: `use lekton::rdf::TermRef;`
//! - to tell the default graph from a named one: `use lekton::rdf::GraphName;`
//! - to add text in a language: `use lekton::rdf::LanguageTag;`
//! - to write statements in the source: `use lekton::rdf::{quad, triple};`
//! - to compare: `use lekton::rdf::iso;`
//! - to canonicalize and hash: `use lekton::canon;`
//! - to name an error in a signature: `use lekton::rdf::{TermError, iso::IsoError};`, `use lekton::nquads::ParseError;`
//!   and `use lekton::canon::CanonError;`
//! - to tell which position of a statement was wrong: `use lekton::rdf::Position;`
//!
//! The constants of the vocabularies are written with their module, as in `vocab::rdf::TYPE` and `vocab::xsd::STRING`.
//! Importing `vocab::rdf` by itself would clash with the module [`rdf`].
//!
//! # Crates
//!
//! Each module is a crate of its own. An application depends on `lekton`. A library that takes or returns RDF depends on
//! `lekton-rdf` alone, so that it does not choose the syntaxes for its users.
//!
//! | Module | Crate | What it does |
//! | --- | --- | --- |
//! | [`rdf`] | `lekton-rdf` | terms, datasets, queries, isomorphism and writing |
//! | `nquads` | `lekton-nquads` | reads N-Quads 1.1 and N-Triples 1.1 |
//! | `canon` | `lekton-canon` | canonicalizes and hashes with RDFC-1.0 |
//!
//! # Documents, terms and ids
//!
//! A [`Document`](rdf::Document) is what a parser returns. It holds quads and the terms they are made of. A quad holds a
//! [`TermId`](rdf::TermId) in each position, a small handle that is cheap to copy and compare. Methods such as
//! [`iri`](rdf::Document::iri), [`string`](rdf::Document::string), [`integer`](rdf::Document::integer) and
//! [`literal`](rdf::Document::literal) add a term and give its id. Each term is added
//! before the call that uses it and not among its arguments, because both change the document. To ask for something,
//! [`get_iri`](rdf::Document::get_iri) and [`get_literal`](rdf::Document::get_literal) find the id without changing the
//! document. [`resolve`](rdf::Document::resolve) gives the term for an id, and [`TermId::display`](rdf::TermId::display)
//! writes it.
//!
//! An id means something only together with the document it came from. Taking an id from one document to another is a mistake
//! that the compiler does not see. It shows when the program runs, because the other document does not know the id, with rare
//! exceptions. [`TermId`](rdf::TermId) lists what happens and describes the exceptions. The constants of [`rdf::vocab`] are
//! valid everywhere.
//!
//! ```
//! use lekton::rdf::{Document, LanguageTag, TermRef};
//!
//! let mut document = Document::new();
//! let book = document.iri("http://example.com/book")?;
//! let title = document.iri("http://purl.org/dc/terms/title")?;
//! let pages = document.iri("http://example.com/pages")?;
//! let german_title = document.lang_literal("Der Prozess", LanguageTag::new("de")?)?;
//! let page_count = document.integer(304)?;
//!
//! document.add(book, title, german_title)?;
//! document.add(book, pages, page_count)?;
//! print!("{document}");
//!
//! if let Some(TermRef::Literal(title)) = document.resolve(german_title) {
//!     println!("the title is {}", title.lexical());
//! }
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! [`Document::extract`](rdf::Document::extract) makes a new document of some quads, such as one graph or the result of a
//! query. The terms of removed quads stay in a document. [`Document::compact`](rdf::Document::compact) returns a new document
//! without them, together with the new id of each term, and leaves the old one as it is.
//!
//! # Blank nodes
//!
//! [`blank`](rdf::Document::blank) gives the node of a label, and [`fresh_blank`](rdf::Document::fresh_blank) a new node
//! without one.
//!
//! The label of a blank node belongs to the file it is in, so `_:b0` in two files names two nodes. Every call of the parser
//! reads one file, and [`Document::merge`](rdf::Document::merge) puts a second file into a document without mixing up
//! their nodes. A file that is read in parts goes through the function `nquads::statements_in`, which passes the labels on from
//! one part to the next.
//!
//! A document writes its blank nodes with the labels of the file. [`TermId::display`](rdf::TermId::display) does so for one
//! term, for example in a message to the author of the file.
//!
//! # Comparing and hashing
//!
//! Two documents that say the same can use different labels, so their text is no way to compare them.
//! [`rdf::iso::isomorphic`] compares two documents. The `canon` module gives isomorphic documents the same text and the
//! same hash, which serves for signatures and for finding duplicates among many. For a few documents with named graphs,
//! other software can give another canonical text, as the docs of the module explain.
//!
//! A test compares with `isomorphic` too, and shows the two canonical texts if the documents differ.
//!
//! ```
//! # #[cfg(all(feature = "canon", feature = "nquads"))] {
//! use lekton::{canon, nquads, rdf::iso};
//!
//! let first = nquads::parse("_:a <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
//! let second = nquads::parse("_:b <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
//! assert!(iso::isomorphic(&first, &second)?);
//!
//! let canonical = canon::canonicalize(&first)?;
//! println!("{}", canonical.hash());
//! # }
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! # Many small datasets
//!
//! A program that keeps many datasets with the same terms shares one [`Dictionary`](rdf::Dictionary) between them. The
//! function `nquads::parse_into` reads into it, and [`Dataset::view`](rdf::Dataset::view) pairs a dataset with it.
//! Code that fills a document fills such a dataset too. [`Document::take_dataset`](rdf::Document::take_dataset) gives the
//! quads and leaves the terms for the next one.
//!
//! # Choosing the indexes
//!
//! A [`Dataset`](rdf::Dataset) answers every [`Pattern`](rdf::Pattern), whichever [`Indexes`](rdf::Indexes) it has. The
//! default suits a dataset that is queried. [`Indexes::MINIMAL`](rdf::Indexes::MINIMAL) suits one that is only built and
//! written. [`Document::with_indexes`](rdf::Document::with_indexes) takes them, and so does `nquads::Options`.
//!
//! # Untrusted input
//!
//! No input makes the library panic or recurse without bound. Comparing and canonicalizing can take exponential time on
//! data made for that purpose, so both stop after a budget and return an error. Keep the budget for data that comes from
//! someone else.
//!
//! Large data of your own can reach the budget of canonicalization too, for example a list of two thousand lists, which is
//! what JSON-LD makes of a line with two thousand points. The `Options` of the `canon` module raise it.
//!
//! # Threads
//!
//! Every type is `Send` and `Sync`, so a document can be read from many threads.
//!
//! # What is supported
//!
//! The library covers RDF 1.1. The parser recognises the syntax of RDF 1.2 and reports it as not supported. A dataset
//! holds only statements that RDF 1.1 allows, so a literal is never a subject and a predicate is always an IRI.
//!
//! # Features
//!
//! Every feature is on by default.
//!
//! - `nquads` and `canon`: the modules of these names.
//! - `std`: seeds the hash of each dictionary from the randomness of the operating system, where the target has one, gives
//!   each dictionary ids of its own, and reads large texts with several threads, whose number `nquads::Options` limits.
//!   Without it the crates need only `alloc`. [`Dictionary`](rdf::Dictionary#untrusted-input) says what the seed means for
//!   untrusted input.
//!
//! # Stability
//!
//! The crates are released together under one version and follow Semantic Versioning. `lekton-scan` shares the version and has
//! no API promise of its own. A new minimum Rust version comes with a minor release. The canonical text and the hash of a
//! dataset stay the same between releases, unless one of them corrects a departure from RDFC-1.0 or follows a corrected
//! RDFC-1.0.
//!
//! A release that corrects a departure from another standard can refuse a text or a term that an earlier one accepted, accept
//! one that it refused, or write a term in another way. The changelog then names it. The crates that check IRIs and language
//! tags have releases of their own, and an update of one of them can change which ones are valid too.
//!
//! A minor release can add kinds of errors, and an error can then get a new kind that is more exact. The constants of
//! [`rdf::vocab`] can stand in a `match` in every release. For any other constant, such as
//! [`Pattern::ANY`](rdf::Pattern::ANY), that is not promised.
//!
//! The order in which a dataset is iterated, the values of ids, the text of error messages, the bytes that the span of an
//! error covers and `Debug` output can change in any release. So can the size of a type, whether it is `UnwindSafe`, the
//! default budgets, the number of steps that a dataset needs, the length from which on a text is read with several threads,
//! the number of these threads, and the time and memory that an operation takes.
#![cfg_attr(all(doctest, feature = "canon", feature = "nquads"), doc = include_str!("../README.md"))]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "canon")]
#[doc(inline)]
pub use lekton_canon as canon;
#[cfg(feature = "nquads")]
#[doc(inline)]
pub use lekton_nquads as nquads;
#[doc(inline)]
pub use lekton_rdf as rdf;
