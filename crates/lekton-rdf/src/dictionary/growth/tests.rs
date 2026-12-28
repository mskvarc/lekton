//! Tests of the free room that growing leaves.

use crate::dictionary::growth::{FIRST_BYTES, FIRST_TERMS, FRACTION, LARGE, MOST_BYTES, push, push_text, step};
use alloc::{string::String, vec::Vec};

#[test]
fn an_empty_buffer_starts_with_room_for_a_small_document() {
    let mut numbers: Vec<u32> = Vec::new();
    push(&mut numbers, 1);
    assert_eq!(numbers.capacity(), FIRST_TERMS);
    let long = "a".repeat(FIRST_BYTES + 1);
    for (text, room) in [("a", FIRST_BYTES), (&long, long.len())] {
        let mut texts = String::new();
        push_text(&mut texts, text);
        assert_eq!((texts.as_str(), texts.capacity()), (text, room));
    }
}

#[test]
fn only_a_full_and_large_buffer_grows_by_a_fraction() {
    // Four bytes for each item, so a buffer is large from this capacity on.
    let large = LARGE / 4;
    assert_eq!(step(large, large, 1, 4), Some(large / FRACTION));
    assert_eq!(step(large, large, large, 4), Some(large));
    assert_eq!(step(large - 1, large - 1, 1, 4), None);
    assert_eq!(step(large - 1, large, 1, 4), None);
    assert_eq!(step(large - 1, large, 2, 4), Some(large / FRACTION));
}

#[test]
fn a_buffer_never_grows_past_the_most_bytes_it_can_have() {
    for size in [1, 4] {
        let most = MOST_BYTES / size;
        assert_eq!(step(most - 10, most - 10, 1, size), Some(10));
        assert_eq!(step(most - 10, most - 10, 10, size), Some(10));
        assert_eq!(step(most - 10, most - 9, 2, size), Some(10));
        let half = most / 2;
        assert_eq!(step(half, half, 1, size), Some(half / FRACTION));
    }
}

#[test]
fn a_large_buffer_keeps_little_free_room() {
    let mut numbers: Vec<u32> = Vec::new();
    for number in 0..100_000 {
        push(&mut numbers, number);
        let free = numbers.capacity() - numbers.len();
        // The first step past the size that counts as large still doubles.
        assert!(
            free * size_of::<u32>() <= LARGE || free <= numbers.len() / FRACTION + 1,
            "{free} of {}",
            numbers.len()
        );
    }
    assert!(numbers.iter().copied().eq(0..100_000));
}

#[test]
fn a_text_longer_than_the_step_gets_the_room_it_needs() {
    let mut texts = String::new();
    push_text(&mut texts, &"a".repeat(LARGE));
    let long = "b".repeat(3 * LARGE);
    push_text(&mut texts, &long);
    assert_eq!(texts.len(), 4 * LARGE);
    assert_eq!(texts.capacity(), texts.len());
    push_text(&mut texts, "c");
    assert!(texts.capacity() > texts.len() && texts.capacity() <= texts.len() + texts.len() / FRACTION);
    assert!(texts.ends_with("bc"));
}
