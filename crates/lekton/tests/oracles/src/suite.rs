//! The suites kept under `tests/suites/`.

use std::{
    fs,
    io,
    path::{Path, PathBuf},
};

/// A W3C test suite that has a manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suite {
    /// RDF 1.1 N-Quads syntax tests.
    NQuads,
    /// RDF 1.1 N-Triples syntax tests.
    NTriples,
    /// RDF Dataset Canonicalization tests of RDFC-1.0.
    RdfCanon,
    /// JSON-LD 1.1 tests of the conversion to RDF.
    JsonLdToRdf,
}

impl Suite {
    /// Every suite, in the order of the enum.
    pub const ALL: [Suite; 4] = [Suite::NQuads, Suite::NTriples, Suite::RdfCanon, Suite::JsonLdToRdf];

    /// The folder that holds the manifest and the files it names.
    #[must_use]
    pub fn directory(self) -> PathBuf {
        let name = match self {
            Suite::NQuads => "rdf-n-quads",
            Suite::NTriples => "rdf-n-triples",
            Suite::RdfCanon => "rdf-canon",
            Suite::JsonLdToRdf => "json-ld-toRdf",
        };
        root().join(name)
    }
}

/// The folder `suites` beside this crate.
#[must_use]
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).with_file_name("suites")
}

/// Every file of N-Quads and N-Triples of the suites, those that no case names included.
///
/// # Errors
///
/// A folder of the suites cannot be listed.
pub fn line_files() -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut folders = vec![root()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
            } else if has_line_syntax(&path) {
                files.push(path);
            }
        }
    }
    files.sort_unstable();
    Ok(files)
}

/// Whether the name of a file says that it holds N-Quads or N-Triples.
fn has_line_syntax(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "nq" || extension == "nt")
}
