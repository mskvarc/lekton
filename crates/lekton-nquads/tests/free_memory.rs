//! The memory that a parsed document keeps free, counted by the allocator.

use allocation_counter::measure;
use lekton_nquads::Options;
use std::fmt::Write;

/// The bytes that `Document::shrink_to_fit` gives back after a text of about so many bytes was read.
fn left_free(length: usize) -> anyhow::Result<i64> {
    let mut text = String::new();
    for number in 0.. {
        if text.len() >= length {
            break;
        }
        writeln!(text, "_:n{number} <http://example.com/value> \"value {number}\" .")?;
    }
    let mut document = Options::new().parse(&text)?;
    Ok(-measure(|| document.shrink_to_fit()).bytes_current)
}

#[test]
fn a_large_text_leaves_no_free_room() -> anyhow::Result<()> {
    assert_eq!(left_free(1 << 16)?, 0);
    // A short text is not worth the time that giving it back takes.
    assert!(left_free(1 << 12)? > 0);
    Ok(())
}
