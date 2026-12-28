//! Writes the static vocabulary modules of `lekton-rdf`.
//!
//! The modules are committed, and a drift test compares them with what this crate generates. Run the binary of this crate
//! after a change to a vocabulary:
//!
//! ```sh
//! cargo run --package lekton-vocab-generator
//! ```
#![forbid(unsafe_code)]

mod constants;
mod table;
mod vocabulary;

use crate::vocabulary::VOCABULARIES;

/// One generated source file of `lekton-rdf`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceFile {
    /// The name of the file in the folder `src/vocab` of `lekton-rdf`.
    pub name: String,
    /// The whole text of the file.
    pub text: String,
}

/// Every generated file, or `None` if the built-in IRIs do not fit into the table that finds them.
///
/// ```
/// let files = lekton_vocab_generator::source_files().unwrap_or_default();
/// assert!(files.iter().any(|file| file.name == "table.rs"));
/// ```
#[must_use]
pub fn source_files() -> Option<Vec<SourceFile>> {
    let table = table::source_file(&VOCABULARIES)?;
    let modules = VOCABULARIES.iter().map(|vocabulary| constants::source_file(vocabulary));
    Some(modules.chain([table]).collect())
}
