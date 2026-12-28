//! The source text of the module that holds the constants of one vocabulary.

use crate::{SourceFile, vocabulary::Vocabulary};

/// The file of one vocabulary.
pub(crate) fn source_file(vocabulary: &Vocabulary) -> SourceFile {
    SourceFile {
        name: format!("{}.rs", vocabulary.prefix),
        text: format!("{}\nuse crate::TermId;\n\n{}", documentation(vocabulary), constants(vocabulary)),
    }
}

/// The `//!` lines, with an example that runs as a test.
fn documentation(vocabulary: &Vocabulary) -> String {
    let example = vocabulary.example.replace('\n', "\n//! ").replace("//! \n", "//!\n");
    format!(
        "//! {}, whose namespace is `{}`.\n//!\n//! ```\n//! {example}\n//! ```\n",
        vocabulary.title, vocabulary.namespace
    )
}

/// One documented constant for each term.
fn constants(vocabulary: &Vocabulary) -> String {
    let constants: Vec<String> = vocabulary
        .terms
        .iter()
        .map(|term| {
            format!(
                "/// `{}:{}`, {}.\npub const {}: TermId = TermId::vocabulary({});\n",
                vocabulary.prefix, term.local, term.meaning, term.constant, term.index
            )
        })
        .collect();
    constants.concat()
}
