//! What the tests of `lekton` compare it with, and where they take their texts and graphs from.
//!
//! - [`suite`]: the suites kept under `tests/suites/` and where their files are.
//! - [`corpus`]: files that are too large for the repository.
//! - [`grammar`]: what the grammars of the standards say about a text.
//! - [`manifest`]: the cases of a W3C suite, read from its manifest.
//! - [`graph_files`]: graphs in the formats of published collections.
//! - [`isomorphism`]: pairs of datasets that are, or are not, isomorphic.
//! - [`look_alikes`]: pairs of graphs that only a search can compare.
//! - [`messages`]: the datasets that a large file is made of.
//! - [`oracle`]: what another parser reads, to compare it with what `lekton` reads.
//! - [`parallel`]: checks that several threads share.
//! - [`readers`]: a text read with `lekton`, with a grammar and with another parser.
//! - [`relabelling`]: copies of a dataset with other labels.
//! - [`respelling`]: statements in other spellings.
//! - [`small_datasets`]: every dataset of a few statements.
//! - [`spelling`]: random lines of N-Triples and N-Quads.
#![forbid(unsafe_code)]

pub mod corpus;
pub mod grammar;
pub mod graph_files;
pub mod isomorphism;
pub mod look_alikes;
pub mod manifest;
pub mod messages;
pub mod oracle;
pub mod parallel;
pub mod readers;
pub mod relabelling;
pub mod respelling;
pub mod small_datasets;
pub mod spelling;
pub mod suite;
