//! Pairs of N-Quads documents that are, or are not, isomorphic.
//!
//! The verdict of a pair is the folder it lies in, and the two documents are the files `<name>-a.nq` and `<name>-b.nq`.
//! The right verdict follows from RDF 1.1 Concepts alone, so it does not depend on an implementation.

use crate::suite;
use std::{fs, io, path::PathBuf};

/// Whether two datasets are isomorphic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verdict {
    /// A bijection of blank nodes turns one dataset into the other.
    Isomorphic,
    /// No bijection of blank nodes does.
    Distinct,
}

/// Two documents and the verdict on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    /// The name the two files share.
    pub name: String,
    /// The verdict.
    pub verdict: Verdict,
    /// The first document.
    pub left: PathBuf,
    /// The second document.
    pub right: PathBuf,
}

/// Lists every pair, those of each verdict in the order of their names.
///
/// # Errors
///
/// Returns the error of the file system if a folder cannot be listed, or [`io::ErrorKind::NotFound`] for a first
/// document whose second is missing.
pub fn pairs() -> io::Result<Vec<Pair>> {
    let mut pairs = Vec::new();
    for (folder, verdict) in [("isomorphic", Verdict::Isomorphic), ("distinct", Verdict::Distinct)] {
        let directory = suite::root().join("isomorphism").join(folder);
        let mut names = Vec::new();
        for entry in fs::read_dir(&directory)? {
            if let Some(name) = entry?.file_name().to_str().and_then(|file| file.strip_suffix("-a.nq")) {
                names.push(name.to_owned());
            }
        }
        names.sort_unstable();
        for name in names {
            let left = directory.join(format!("{name}-a.nq"));
            let right = directory.join(format!("{name}-b.nq"));
            if !right.is_file() {
                return Err(io::Error::new(io::ErrorKind::NotFound, right.display().to_string()));
            }
            pairs.push(Pair { name, verdict, left, right });
        }
    }
    Ok(pairs)
}
