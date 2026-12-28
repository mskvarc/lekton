//! What a dictionary accepts, what it refuses, and that equal terms get one id.

use lekton_rdf::{
    Dictionary,
    LanguageTag,
    TermError,
    TermErrorKind,
    TermId,
    TermKind,
    TermRef,
    term::{IriStr, LiteralRef},
    vocab::{rdf, xsd},
};

/// The literal behind an id.
fn literal(dictionary: &Dictionary, id: TermId) -> Option<LiteralRef<'_>> {
    dictionary.resolve(id).and_then(TermRef::as_literal)
}

/// What an error says about a refused text.
fn about(error: &TermError) -> (TermErrorKind, Option<&str>, Option<usize>) {
    (error.kind(), error.input(), error.offset())
}

#[test]
fn an_iri_is_kept_as_written() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    // RDF 1.1 Concepts section 3.2 compares IRIs as text, so none of these equals another.
    let texts = [
        "http://example.com",
        "http://example.com/",
        "HTTP://example.com/",
        "http://example.com:80/",
        "http://example.com/%7Euser",
        "http://example.com/~user",
        "http://example.com/a/../b",
        "http://example.com/r\u{E9}sum\u{E9}",
        "urn:isbn:0451450523",
        "a:",
    ];
    let ids = texts.iter().map(|text| dictionary.iri(text)).collect::<Result<Vec<_>, _>>()?;
    for (index, (id, text)) in ids.iter().zip(texts).enumerate() {
        assert_eq!(id.kind(), TermKind::Iri);
        assert_eq!(dictionary.resolve(*id).and_then(TermRef::as_iri).map(IriStr::as_str), Some(text));
        assert_eq!(dictionary.iri(text)?, *id);
        assert_eq!(dictionary.get_iri(text), Some(*id));
        assert!(!ids[..index].contains(id));
    }
    assert_eq!(dictionary.len(), texts.len());
    Ok(())
}

#[test]
fn a_text_that_is_no_iri_is_refused_and_not_added() {
    let mut dictionary = Dictionary::new();
    for (text, offset) in [("http://example.com/a b", 20), ("http://example.com/<", 19), ("http://example.com/%zz", 19)] {
        let error = dictionary.iri(text).unwrap_err();
        assert_eq!(about(&error), (TermErrorKind::InvalidIri, Some(text), Some(offset)));
        assert_eq!(dictionary.get_iri(text), None);
    }
    for relative in ["", "alice", "/alice", "//example.com/alice", "#alice", "?a:b"] {
        assert_eq!(dictionary.iri(relative).unwrap_err().kind(), TermErrorKind::InvalidIri, "{relative:?}");
    }
    assert!(dictionary.is_empty());
}

#[test]
fn a_literal_is_its_text_and_its_datatype() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let own = dictionary.iri("http://example.com/metre")?;
    let count = dictionary.len();
    let parts = [
        ("1", xsd::INTEGER),
        ("01", xsd::INTEGER),
        ("1", xsd::STRING),
        ("1", own),
        ("", xsd::STRING),
        ("not a number", xsd::INTEGER),
        ("a\nb\0", xsd::STRING),
    ];
    for (index, (lexical, datatype)) in parts.into_iter().enumerate() {
        assert_eq!(dictionary.get_literal(lexical, datatype), None);
        let id = dictionary.literal(lexical, datatype)?;
        assert_eq!(dictionary.len(), count + index + 1);
        assert_eq!(dictionary.literal(lexical, datatype)?, id);
        assert_eq!(dictionary.get_literal(lexical, datatype), Some(id));
        let literal = literal(&dictionary, id).unwrap();
        assert_eq!((literal.lexical(), literal.datatype(), literal.language()), (lexical, datatype, None));
    }
    Ok(())
}

#[test]
fn a_datatype_that_a_literal_cannot_have_is_refused() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    // RDF 1.2 Concepts reserves this name, which an RDF 1.1 literal could not say anything meaningful with.
    let directional = dictionary.iri("http://www.w3.org/1999/02/22-rdf-syntax-ns#dirLangString")?;
    let blank = dictionary.fresh_blank()?;
    let text = dictionary.literal("text", xsd::STRING)?;
    let tagged = dictionary.lang_literal("text", LanguageTag::new("en")?)?;
    let count = dictionary.len();
    for (datatype, kind) in [
        (rdf::LANG_STRING, TermErrorKind::ReservedDatatype),
        (directional, TermErrorKind::ReservedDatatype),
        (blank, TermErrorKind::NotADatatype),
        (text, TermErrorKind::NotADatatype),
        (tagged, TermErrorKind::NotADatatype),
    ] {
        let error = dictionary.literal("text", datatype).unwrap_err();
        assert_eq!(about(&error), (kind, None, None));
        assert_eq!(error.term(), Some(datatype));
        assert_eq!(dictionary.get_literal("text", datatype), None);
    }
    assert_eq!(dictionary.len(), count);
    Ok(())
}

#[test]
fn a_datatype_of_another_dictionary_is_unknown() -> anyhow::Result<()> {
    let foreign = Dictionary::new().iri("http://example.com/metre")?;
    let mut dictionary = Dictionary::new();
    let error = dictionary.literal("12", foreign).unwrap_err();
    assert_eq!((error.kind(), error.term()), (TermErrorKind::UnknownTerm, Some(foreign)));
    assert_eq!(
        error.to_string(),
        "an IRI is not in the dictionary, so its id comes from another document or dictionary, whose terms `merge` takes over"
    );
    assert_eq!(dictionary.get_literal("12", foreign), None);
    Ok(())
}

#[test]
fn a_language_tag_is_kept_in_lowercase() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let colour = dictionary.lang_literal("colour", LanguageTag::new("en-GB")?)?;
    for tag in ["en-GB", "en-gb", "EN-GB", "eN-Gb"] {
        assert_eq!(dictionary.lang_literal("colour", LanguageTag::new(tag)?)?, colour);
        assert_eq!(dictionary.get_lang_literal("colour", LanguageTag::new(tag)?), Some(colour));
    }
    assert_eq!(dictionary.len(), 1);
    let read = literal(&dictionary, colour).unwrap();
    assert_eq!((read.lexical(), read.datatype()), ("colour", rdf::LANG_STRING));
    assert_eq!(read.language().map(LanguageTag::as_str), Some("en-gb"));
    Ok(())
}

#[test]
fn a_literal_differs_by_its_language() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let (german, english) = (LanguageTag::new("de")?, LanguageTag::new("en")?);
    let hand = dictionary.lang_literal("Hand", german)?;
    assert_eq!(dictionary.get_lang_literal("Hand", english), None);
    assert_ne!(dictionary.lang_literal("Hand", english)?, hand);
    assert_ne!(dictionary.literal("Hand", xsd::STRING)?, hand);
    assert_eq!(dictionary.get_literal("Hand", rdf::LANG_STRING), None);
    assert_eq!(dictionary.len(), 3);
    Ok(())
}

#[test]
fn an_id_outside_the_dictionary_resolves_to_nothing() -> anyhow::Result<()> {
    let mut other = Dictionary::new();
    let foreign = [other.iri("http://example.com/")?, other.fresh_blank()?, other.literal("", xsd::STRING)?];
    let dictionary = Dictionary::new();
    for id in foreign {
        assert!(other.resolve(id).is_some());
        assert!(dictionary.resolve(id).is_none());
    }
    Ok(())
}

#[test]
fn a_clone_keeps_the_ids_and_grows_on_its_own() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let alice = dictionary.iri("http://example.com/alice")?;
    let mut clone = dictionary.clone();
    clone.iri("http://example.com/bob")?;
    assert_eq!(clone.get_iri("http://example.com/alice"), Some(alice));
    assert_eq!(dictionary.get_iri("http://example.com/bob"), None);
    Ok(())
}
