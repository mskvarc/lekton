//! The cases of a W3C suite, read from its manifest.
//!
//! The RDF suites write their manifests in Turtle, and the JSON-LD suite writes its own in JSON.

mod error;
mod json_ld;
#[cfg(test)]
mod tests;
mod turtle;

use crate::suite::Suite;
pub use error::ManifestError;
use std::path::PathBuf;

/// What a suite expects of a case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaseKind {
    /// The input is a document of the syntax.
    PositiveSyntax,
    /// The input is not a document of the syntax.
    NegativeSyntax,
    /// The canonical form of the input equals the expected file.
    CanonicalForm,
    /// The labels issued for the blank nodes of the input equal the expected map.
    CanonicalMap,
    /// Canonicalization of the input fails.
    CanonicalRefusal,
    /// The quads of the input equal the expected file.
    Evaluation,
    /// Conversion of the input fails.
    EvaluationRefusal,
}

/// The hash function a canonicalization case names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum CaseHash {
    /// SHA-256, which RDFC-1.0 uses unless a case says otherwise.
    #[default]
    Sha256,
    /// SHA-384.
    Sha384,
}

/// One case of a suite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    /// The fragment the manifest names the case by, such as `test001c`.
    pub id: String,
    /// What the suite expects.
    pub kind: CaseKind,
    /// The file the case reads.
    pub action: PathBuf,
    /// The file that holds the expected output, for a case that has one.
    pub result: Option<PathBuf>,
    /// The hash function of a canonicalization case, and SHA-256 elsewhere.
    pub hash: CaseHash,
}

/// Reads the cases of a suite in the order its manifest lists them.
///
/// # Errors
///
/// Returns [`ManifestError`] if the manifest cannot be read, is not valid, or describes a case that lacks a property.
pub fn load(suite: Suite) -> Result<Vec<Case>, ManifestError> {
    match suite {
        Suite::NQuads | Suite::NTriples | Suite::RdfCanon => turtle::load(&suite.directory()),
        Suite::JsonLdToRdf => json_ld::load(&suite.directory()),
    }
}
