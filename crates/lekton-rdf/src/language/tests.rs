//! Tests of the check and the equality of language tags.

use crate::{LanguageTag, TermErrorKind};
use alloc::{format, string::ToString};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash};

/// The hash of a value under a fixed seed.
fn hash(value: impl Hash) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(value)
}

#[test]
fn well_formed_tags_of_rfc_5646_are_accepted() {
    // The examples of RFC 5646 appendix A, one for each kind of tag.
    for tag in [
        "de",
        "i-enochian",
        "zh-Hant",
        "zh-cmn-Hans-CN",
        "sr-Latn-RS",
        "sl-rozaj-biske",
        "de-CH-1901",
        "es-419",
        "x-whatever",
        "en-a-myext-b-another",
    ] {
        assert_eq!(LanguageTag::new(tag).unwrap().as_str(), tag);
    }
}

#[test]
fn other_texts_are_refused_with_the_place_of_the_defect() {
    // The syntactically invalid tag `a-DE` stands in RFC 5646 appendix A too.
    for (text, offset) in [("", 0), ("a-DE", 0), ("en_GB", 2), ("en-", 3), ("de-\u{E4}", 3), ("en GB", 2)] {
        let error = LanguageTag::new(text).unwrap_err();
        assert_eq!((error.kind(), error.input()), (TermErrorKind::InvalidLanguageTag, Some(text)));
        assert_eq!(error.offset(), Some(offset), "{text:?}");
    }
}

#[test]
fn the_case_of_the_letters_does_not_count() -> anyhow::Result<()> {
    let (upper, lower) = (LanguageTag::new("EN-GB")?, LanguageTag::new("en-gb")?);
    assert_eq!(upper, lower);
    assert_eq!(hash(upper), hash(lower));
    assert!(upper == "en-GB" && upper == *"En-gB");
    assert_ne!(upper, LanguageTag::new("en")?);
    assert_eq!(upper.as_str(), "EN-GB");
    Ok(())
}

#[test]
fn a_tag_past_the_length_limit_is_refused_for_its_length() {
    let subtags = "-aaaaaaaa".repeat(7281);
    let longest = format!("x{subtags}-aaaa");
    assert_eq!(longest.len(), 65_535);
    assert!(LanguageTag::new(&longest).is_ok());
    let longer = format!("{longest}a");
    let error = LanguageTag::new(&longer).unwrap_err();
    assert_eq!(
        (error.kind(), error.input(), error.offset()),
        (TermErrorKind::InvalidLanguageTag, Some(longer.as_str()), None)
    );
    assert!(error.to_string().ends_with("... has 65536 bytes, and a language tag has at most 65535"));
}
