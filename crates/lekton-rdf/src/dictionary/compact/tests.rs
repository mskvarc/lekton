//! Giving back the free room of the buffers.

use crate::{Dictionary, LanguageTag, TermError, TermId, vocab};
use std::{format, vec::Vec};

/// Adds terms of every kind that has a text, and returns their ids.
fn add_terms(dictionary: &mut Dictionary, count: u32) -> Result<Vec<TermId>, TermError> {
    let mut ids = Vec::new();
    for number in 0..count {
        ids.push(dictionary.iri(&format!("http://example.com/{number}"))?);
        ids.push(dictionary.literal(&format!("value {number}"), vocab::xsd::STRING)?);
        ids.push(dictionary.lang_literal(&format!("text {number}"), LanguageTag::new("en")?)?);
    }
    Ok(ids)
}

#[test]
fn no_room_is_left_and_every_term_keeps_its_id() {
    // One term of each kind leaves room in the lookup tables, and many leave it in the buffers.
    for count in [1, if cfg!(miri) { 50 } else { 1_000 }] {
        let mut dictionary = Dictionary::new();
        let ids = add_terms(&mut dictionary, count).unwrap();
        assert!(dictionary.free_room() > 0);
        dictionary.shrink_to_fit();
        assert_eq!(dictionary.free_room(), 0);
        assert_eq!(add_terms(&mut dictionary, count).unwrap(), ids);
        assert_eq!(dictionary.len(), ids.len());
    }
}

#[test]
fn terms_are_added_after_the_room_was_given_back() {
    let mut shrunk = Dictionary::new();
    // A clone gives the same ids.
    let mut plain = shrunk.clone();
    shrunk.shrink_to_fit();
    for count in [1, 10, 100, 2_000].into_iter().take(if cfg!(miri) { 3 } else { 4 }) {
        assert_eq!(add_terms(&mut shrunk, count).unwrap(), add_terms(&mut plain, count).unwrap());
        shrunk.shrink_to_fit();
    }
    assert_eq!(shrunk.len(), plain.len());
}
