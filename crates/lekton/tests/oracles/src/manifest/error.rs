//! Why a manifest could not be read.

use oxttl::TurtleSyntaxError;
use std::{
    error::Error,
    fmt::{Display, Formatter, Result},
    io,
    path::PathBuf,
};

/// Why a manifest could not be read.
#[derive(Debug)]
#[non_exhaustive]
pub enum ManifestError {
    /// The manifest file could not be read.
    Read {
        /// The manifest.
        path: PathBuf,
        /// The failure of the file system.
        source: io::Error,
    },
    /// The manifest is not Turtle.
    Turtle {
        /// The manifest.
        path: PathBuf,
        /// The first syntax error.
        source: TurtleSyntaxError,
    },
    /// The manifest is not JSON.
    Json {
        /// The manifest.
        path: PathBuf,
        /// The first syntax error.
        source: serde_json::Error,
    },
    /// An entry, or the manifest itself, lacks a property it needs.
    Missing {
        /// The manifest or the entry that lacks it.
        entry: String,
        /// The property.
        property: &'static str,
    },
    /// An entry has a type or a value that no suite defines.
    Unknown {
        /// The entry.
        entry: String,
        /// The type or value.
        value: String,
    },
}

impl Display for ManifestError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ManifestError::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            ManifestError::Turtle { path, source } => write!(f, "invalid turtle in {}: {source}", path.display()),
            ManifestError::Json { path, source } => write!(f, "invalid json in {}: {source}", path.display()),
            ManifestError::Missing { entry, property } => write!(f, "`{entry}` has no {property}"),
            ManifestError::Unknown { entry, value } => write!(f, "`{entry}` has the unknown value `{value}`"),
        }
    }
}

impl Error for ManifestError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ManifestError::Read { source, .. } => Some(source),
            ManifestError::Turtle { source, .. } => Some(source),
            ManifestError::Json { source, .. } => Some(source),
            ManifestError::Missing { .. } | ManifestError::Unknown { .. } => None,
        }
    }
}
