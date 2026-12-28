//! Writes the generated files into the source folder of `lekton-rdf`.
#![forbid(unsafe_code)]

use lekton_vocab_generator::source_files;
use std::{fs, io, path::Path};

fn main() -> io::Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../lekton-rdf/src/vocab");
    let files = source_files().ok_or_else(|| io::Error::other("no pair of multipliers gives each built-in IRI a slot of its own"))?;
    for file in files {
        fs::write(folder.join(file.name), file.text)?;
    }
    Ok(())
}
