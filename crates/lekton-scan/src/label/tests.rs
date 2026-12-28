//! The label rule, held to a plain reading of its production.

use crate::{
    find_blank_node_label_end,
    label::{begins_label, continues_label, reference},
};
use proptest::{prelude::ProptestConfig, prop_assert_eq, proptest};
use std::format;

/// Characters on both sides of every range of the production, ASCII ones that are never in a label, and dots.
const NEAR_EVERY_BOUND: &str = r"[-./0-9:;@A-Z\[_`a-z{\x7F\u{B6}-\u{B8}\u{BF}-\u{F9}\u{2FE}-\u{301}\u{36E}-\u{380}\u{1FFE}-\u{2001}\u{200B}-\u{200E}\u{203E}-\u{2041}\u{206F}-\u{2071}\u{218E}-\u{2191}\u{2BFF}-\u{2C01}\u{2FEE}-\u{3002}\u{D7FE}\u{D7FF}\u{F8FF}-\u{F901}\u{FDCE}-\u{FDF1}\u{FFFC}-\u{10001}\u{EFFFE}-\u{F0001}]{0,40}";

#[test]
fn every_character_begins_and_continues_a_label_as_the_production_says() {
    let step = if cfg!(miri) { 4099 } else { 1 };
    for character in ('\0'..=char::MAX).step_by(step) {
        assert_eq!(begins_label(character), reference::begins(character), "{character:?} at the start");
        assert_eq!(continues_label(character), reference::ends(character), "{character:?} later");
    }
}

#[test]
fn a_label_can_begin_with_a_letter_a_digit_or_an_underscore() {
    for label in ["a", "Z", "0", "9", "_", "__", "b0", "0b", "žltý", "日本語", "\u{10000}"] {
        assert_eq!(find_blank_node_label_end(label), Some(label.len()), "{label:?}");
    }
}

#[test]
fn a_label_cannot_begin_with_a_character_that_only_continues_one() {
    for text in ["-a", ".a", "\u{B7}a", "\u{300}a", "\u{36F}a", "\u{203F}a", "\u{2040}a"] {
        assert_eq!(find_blank_node_label_end(text), None, "{text:?}");
    }
    for label in ["a-", "a.a", "a\u{B7}", "a\u{300}", "a\u{36F}", "a\u{203F}", "a\u{2040}"] {
        assert_eq!(find_blank_node_label_end(label), Some(label.len()), "{label:?}");
    }
}

#[test]
fn a_dot_can_stand_anywhere_but_at_the_start_and_the_end() {
    for label in ["a.b", "a..b", "a.-", "1.2.3"] {
        assert_eq!(find_blank_node_label_end(label), Some(label.len()), "{label:?}");
    }
    for (text, end) in [("a.", 1), ("a...", 1), ("a.b.", 3), ("a. .", 1), ("a..b...\n", 4), ("ž.", 2), ("a.ž..", 4)] {
        assert_eq!(find_blank_node_label_end(text), Some(end), "{text:?}");
    }
    for text in [".", "..", ".a"] {
        assert_eq!(find_blank_node_label_end(text), None, "{text:?}");
    }
}

#[test]
fn a_colon_is_not_part_of_a_label() {
    assert_eq!(find_blank_node_label_end(":a"), None);
    assert_eq!(find_blank_node_label_end("abc:def"), Some(3));
}

#[test]
fn text_without_a_label_has_no_end() {
    for text in ["", " ", " a", "<", "\"a", "\u{D7}", "\u{37E}", "\u{F0000}"] {
        assert_eq!(find_blank_node_label_end(text), None, "{text:?}");
    }
}

#[test]
fn a_label_ends_before_the_first_character_outside_the_production() {
    for stop in [
        ' ', '\t', '\n', '<', '"', '/', ':', '@', '^', '`', '{', '\u{7F}', '\u{D7}', '\u{37E}', '\u{2041}', '\u{FFFE}',
    ] {
        for run in ["a", "genid7f3e2a", "f47ac10b-58cc-4372-a567-0e02b2c3d479", "štítok-číslo-1", "日本語"] {
            let text = format!("{run}{stop}a");
            assert_eq!(find_blank_node_label_end(&text), Some(run.len()), "{text:?}");
        }
    }
}

#[test]
fn a_label_of_any_length_is_read_to_its_end() {
    for unit in ["a", "-", ".", "ž", "a.", "ž.", "日-"] {
        for count in 0..if cfg!(miri) { 20 } else { 200 } {
            let text = format!("_{}", unit.repeat(count));
            assert_eq!(find_blank_node_label_end(&text), reference::end(&text), "{text:?}");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 8 } else { 4096 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn labels_agree_with_the_plain_reading_of_the_production(ascii in "[A-Za-z0-9_.:-]{0,20}", rest in NEAR_EVERY_BOUND) {
        let text = format!("{ascii}{rest}");
        prop_assert_eq!(find_blank_node_label_end(&text), reference::end(&text));
    }
}
