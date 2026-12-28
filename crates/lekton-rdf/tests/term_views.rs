//! How the views of terms show and compare.

use lekton_rdf::{BlankScope, Dictionary, Document, LanguageTag, TermRef, vocab};

#[test]
fn an_iri_shows_and_compares_as_its_text() {
    let dictionary = Dictionary::new();
    let iri = dictionary.resolve(vocab::rdf::NIL).and_then(TermRef::as_iri).unwrap();
    let text = "http://www.w3.org/1999/02/22-rdf-syntax-ns#nil";
    assert_eq!(iri.to_string(), text);
    assert_eq!(format!("{iri:?}"), format!("{text:?}"));
    assert_eq!(format!("{iri:>50}|{iri:.4}"), format!("{text:>50}|http"));
    assert_eq!(iri.as_ref() as &str, text);
    assert!(iri == text && iri == *text);
    assert!(iri != "http://www.w3.org/" && iri != *"");
}

#[test]
fn a_language_tag_shows_as_its_text() -> anyhow::Result<()> {
    let tag = LanguageTag::new("en-GB")?;
    assert_eq!((tag.to_string(), format!("{tag:?}")), (String::from("en-GB"), String::from("\"en-GB\"")));
    assert_eq!(format!("{tag:>6}"), " en-GB");
    assert_eq!(tag.as_ref() as &str, "en-GB");
    assert!(tag != "en" && tag != *"de");
    Ok(())
}

#[test]
fn a_literal_gives_its_datatype_as_an_id_and_as_an_iri() -> anyhow::Result<()> {
    let mut document = Document::new();
    let metre = document.iri("http://example.com/metre")?;
    for (term, datatype, iri) in [
        (document.literal("12", metre)?, metre, "http://example.com/metre"),
        (document.string("12")?, vocab::xsd::STRING, "http://www.w3.org/2001/XMLSchema#string"),
        (
            document.lang_literal("zw\u{F6}lf", LanguageTag::new("de")?)?,
            vocab::rdf::LANG_STRING,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString",
        ),
    ] {
        let literal = document.resolve(term).and_then(TermRef::as_literal).unwrap();
        assert_eq!((literal.datatype(), literal.datatype_iri().as_str()), (datatype, iri));
        assert_eq!(document.resolve(literal.datatype()), Some(TermRef::Iri(literal.datatype_iri())));
    }
    Ok(())
}

#[test]
fn a_dictionary_and_a_scope_are_empty_until_a_term_is_added() -> anyhow::Result<()> {
    let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    assert!(dictionary.is_empty() && scope.is_empty());
    dictionary.blank(&mut scope, "a")?;
    assert!(!dictionary.is_empty() && !scope.is_empty());
    let mut literals = Dictionary::new();
    literals.literal("", vocab::xsd::STRING)?;
    let mut iris = Dictionary::new();
    iris.iri("a:")?;
    assert!(!literals.is_empty() && !iris.is_empty());
    Ok(())
}
