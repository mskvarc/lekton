//! Giving back the free room of a document.

use crate::{Document, vocab::xsd};
use std::format;

#[test]
fn no_room_is_left_for_terms_and_labels() {
    let mut document = Document::new();
    for number in 0..if cfg!(miri) { 50 } else { 1_000 } {
        document.iri(&format!("http://example.com/{number}")).unwrap();
        document.blank(&format!("n{number}")).unwrap();
        document.literal(&format!("{number}"), xsd::INTEGER).unwrap();
    }
    assert!(document.dictionary().free_room() > 0 && document.blank_scope().free_room() > 0);
    document.shrink_to_fit();
    assert_eq!((document.dictionary().free_room(), document.blank_scope().free_room()), (0, 0));
}
