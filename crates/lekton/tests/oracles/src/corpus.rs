//! The files that `tests/corpus/fetch.sh` brings, which are too large for the repository.
//!
//! The variable `LEKTON_CORPUS` names their directory. Without it a test that needs them says so and passes.

use flate2::read::MultiGzDecoder;
use std::{
    env,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

/// The directory of a source, or `None` if no variable names the corpus.
///
/// # Panics
///
/// The corpus is named, and the source is not in it.
#[must_use]
pub fn source(name: &str) -> Option<PathBuf> {
    let Some(corpus) = env::var_os("LEKTON_CORPUS") else {
        eprintln!("LEKTON_CORPUS is not set, so {name} is not read");
        return None;
    };
    let folder = PathBuf::from(corpus).join(name);
    assert!(folder.is_dir(), "{} is missing, and tests/corpus/fetch.sh brings it", folder.display());
    Some(folder)
}

/// The files below a folder whose names end with one of `endings`, by path.
///
/// # Errors
///
/// A folder cannot be listed.
pub fn files(folder: &Path, endings: &[&str]) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            let name = path.to_string_lossy();
            if path.is_dir() {
                folders.push(path);
            } else if endings.iter().any(|ending| name.ends_with(ending)) {
                files.push(path);
            }
        }
    }
    files.sort_unstable();
    Ok(files)
}

/// The text of a file, which is unpacked if its name ends with `.gz`.
///
/// # Errors
///
/// The file cannot be read, or it is not UTF-8.
pub fn text(path: &Path) -> io::Result<String> {
    let mut text = String::new();
    if path.extension().is_some_and(|extension| extension == "gz") {
        MultiGzDecoder::new(File::open(path)?).read_to_string(&mut text)?;
    } else {
        File::open(path)?.read_to_string(&mut text)?;
    }
    Ok(text)
}
