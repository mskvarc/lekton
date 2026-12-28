//! Compares the committed vocabulary modules of `lekton-rdf` with what the generator writes.

use lekton_vocab_generator::{SourceFile, source_files};
use std::{fs, io, path::Path};

/// Every file in the folder of the vocabulary modules, in the order of the names.
fn committed_files() -> io::Result<Vec<SourceFile>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../lekton-rdf/src/vocab");
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        files.push(SourceFile {
            name: entry.file_name().to_string_lossy().into_owned(),
            text: fs::read_to_string(entry.path())?,
        });
    }
    files.sort_by(|first, second| first.name.cmp(&second.name));
    Ok(files)
}

#[test]
fn committed_files_equal_the_generated_ones() {
    let mut generated = source_files().unwrap();
    generated.sort_by(|first, second| first.name.cmp(&second.name));
    let committed = committed_files().unwrap();
    let names = |files: &[SourceFile]| files.iter().map(|file| file.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&committed), names(&generated));
    for (committed, generated) in committed.iter().zip(&generated) {
        assert_eq!(
            committed.text, generated.text,
            "{} differs, so run `cargo run --package lekton-vocab-generator`",
            generated.name
        );
    }
}
