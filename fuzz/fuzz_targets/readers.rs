//! Reads any text with `lekton`, with the grammars that the standards print and with another parser, which have to agree on whether
//! it is N-Quads or N-Triples and on every term.
#![no_main]

use lekton_oracles::{grammar::Format, readers::Readers};
use libfuzzer_sys::fuzz_target;
use std::{io, sync::LazyLock};

/// The readers with their grammars.
static READERS: LazyLock<io::Result<Readers>> = LazyLock::new(Readers::new);

fuzz_target!(|text: &str| {
    let readers = READERS.as_ref();
    assert!(readers.is_ok(), "the grammars cannot be read");
    for format in Format::ALL {
        let verdict = readers.map(|readers| readers.read(text, format));
        assert!(matches!(verdict, Ok(Ok(_))), "{format:?}: {verdict:?}");
    }
});
