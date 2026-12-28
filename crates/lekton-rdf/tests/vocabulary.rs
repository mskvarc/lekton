//! Every built-in constant with its IRI, checked in both directions.

use lekton_rdf::{
    Dictionary,
    TermId,
    TermRef,
    term::IriStr,
    vocab::{rdf, rdfs, xsd},
};
use std::collections::BTreeSet;

/// The constants of `rdf` and the text after the namespace.
const RDF: [(TermId, &str); 22] = [
    (rdf::TYPE, "type"),
    (rdf::PROPERTY, "Property"),
    (rdf::FIRST, "first"),
    (rdf::REST, "rest"),
    (rdf::NIL, "nil"),
    (rdf::LIST, "List"),
    (rdf::LANG_STRING, "langString"),
    (rdf::HTML, "HTML"),
    (rdf::XML_LITERAL, "XMLLiteral"),
    (rdf::JSON, "JSON"),
    (rdf::PLAIN_LITERAL, "PlainLiteral"),
    (rdf::VALUE, "value"),
    (rdf::DIRECTION, "direction"),
    (rdf::LANGUAGE, "language"),
    (rdf::COMPOUND_LITERAL, "CompoundLiteral"),
    (rdf::ALT, "Alt"),
    (rdf::BAG, "Bag"),
    (rdf::SEQ, "Seq"),
    (rdf::STATEMENT, "Statement"),
    (rdf::SUBJECT, "subject"),
    (rdf::PREDICATE, "predicate"),
    (rdf::OBJECT, "object"),
];

/// The constants of `rdfs` and the text after the namespace.
const RDFS: [(TermId, &str); 15] = [
    (rdfs::LABEL, "label"),
    (rdfs::COMMENT, "comment"),
    (rdfs::SEE_ALSO, "seeAlso"),
    (rdfs::IS_DEFINED_BY, "isDefinedBy"),
    (rdfs::RESOURCE, "Resource"),
    (rdfs::CLASS, "Class"),
    (rdfs::LITERAL, "Literal"),
    (rdfs::DATATYPE, "Datatype"),
    (rdfs::SUB_CLASS_OF, "subClassOf"),
    (rdfs::SUB_PROPERTY_OF, "subPropertyOf"),
    (rdfs::DOMAIN, "domain"),
    (rdfs::RANGE, "range"),
    (rdfs::CONTAINER, "Container"),
    (rdfs::CONTAINER_MEMBERSHIP_PROPERTY, "ContainerMembershipProperty"),
    (rdfs::MEMBER, "member"),
];

/// The constants of `xsd` and the text after the namespace.
const XSD: [(TermId, &str); 39] = [
    (xsd::STRING, "string"),
    (xsd::BOOLEAN, "boolean"),
    (xsd::DECIMAL, "decimal"),
    (xsd::INTEGER, "integer"),
    (xsd::DOUBLE, "double"),
    (xsd::FLOAT, "float"),
    (xsd::DATE, "date"),
    (xsd::TIME, "time"),
    (xsd::DATE_TIME, "dateTime"),
    (xsd::DATE_TIME_STAMP, "dateTimeStamp"),
    (xsd::G_YEAR, "gYear"),
    (xsd::G_MONTH, "gMonth"),
    (xsd::G_DAY, "gDay"),
    (xsd::G_YEAR_MONTH, "gYearMonth"),
    (xsd::G_MONTH_DAY, "gMonthDay"),
    (xsd::DURATION, "duration"),
    (xsd::YEAR_MONTH_DURATION, "yearMonthDuration"),
    (xsd::DAY_TIME_DURATION, "dayTimeDuration"),
    (xsd::BYTE, "byte"),
    (xsd::SHORT, "short"),
    (xsd::INT, "int"),
    (xsd::LONG, "long"),
    (xsd::UNSIGNED_BYTE, "unsignedByte"),
    (xsd::UNSIGNED_SHORT, "unsignedShort"),
    (xsd::UNSIGNED_INT, "unsignedInt"),
    (xsd::UNSIGNED_LONG, "unsignedLong"),
    (xsd::POSITIVE_INTEGER, "positiveInteger"),
    (xsd::NON_NEGATIVE_INTEGER, "nonNegativeInteger"),
    (xsd::NEGATIVE_INTEGER, "negativeInteger"),
    (xsd::NON_POSITIVE_INTEGER, "nonPositiveInteger"),
    (xsd::HEX_BINARY, "hexBinary"),
    (xsd::BASE64_BINARY, "base64Binary"),
    (xsd::ANY_URI, "anyURI"),
    (xsd::LANGUAGE, "language"),
    (xsd::NORMALIZED_STRING, "normalizedString"),
    (xsd::TOKEN, "token"),
    (xsd::NMTOKEN, "NMTOKEN"),
    (xsd::NAME, "Name"),
    (xsd::NC_NAME, "NCName"),
];

/// Every constant with its whole IRI.
fn constants() -> impl Iterator<Item = (TermId, String)> {
    let in_namespace = |namespace: &'static str| move |(id, local): (TermId, &str)| (id, format!("{namespace}{local}"));
    let rdf = RDF.into_iter().map(in_namespace("http://www.w3.org/1999/02/22-rdf-syntax-ns#"));
    let rdfs = RDFS.into_iter().map(in_namespace("http://www.w3.org/2000/01/rdf-schema#"));
    let xsd = XSD.into_iter().map(in_namespace("http://www.w3.org/2001/XMLSchema#"));
    rdf.chain(rdfs).chain(xsd)
}

#[test]
fn a_new_dictionary_resolves_every_constant_to_its_iri() {
    let dictionary = Dictionary::new();
    for (id, iri) in constants() {
        let resolved = dictionary.resolve(id).and_then(TermRef::as_iri);
        assert_eq!(resolved.map(IriStr::as_str), Some(iri.as_str()));
    }
}

#[test]
fn adding_the_iri_of_a_constant_gives_the_constant() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    for (id, iri) in constants() {
        assert_eq!(dictionary.get_iri(&iri), Some(id), "{iri}");
        assert_eq!(dictionary.iri(&iri)?, id, "{iri}");
    }
    assert!(dictionary.is_empty());
    Ok(())
}

#[test]
fn no_two_constants_are_the_same() {
    let ids: BTreeSet<TermId> = constants().map(|(id, _)| id).collect();
    assert_eq!(ids.len(), constants().count());
}

#[test]
fn a_constant_stands_in_a_match() -> anyhow::Result<()> {
    /// The name of a datatype that a program treats in a way of its own.
    const fn name(datatype: TermId) -> Option<&'static str> {
        match datatype {
            xsd::STRING => Some("text"),
            xsd::INTEGER | xsd::LONG => Some("number"),
            _ => None,
        }
    }
    let mut dictionary = Dictionary::new();
    assert_eq!(name(dictionary.iri("http://www.w3.org/2001/XMLSchema#string")?), Some("text"));
    assert_eq!(name(dictionary.iri("http://www.w3.org/2001/XMLSchema#long")?), Some("number"));
    assert_eq!(name(dictionary.iri("http://example.com/metre")?), None);
    Ok(())
}

#[test]
fn an_iri_close_to_a_constant_is_another_term() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    for (id, iri) in constants() {
        for close in [format!("{iri}x"), iri.replacen("http:", "https:", 1), iri.to_ascii_uppercase()] {
            assert_eq!(dictionary.get_iri(&close), None);
            assert_ne!(dictionary.iri(&close)?, id);
        }
    }
    assert_eq!(dictionary.get_iri("http://w3.org/"), None);
    Ok(())
}
