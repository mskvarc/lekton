//! Tests of the search for a table, on more IRIs than the vocabularies have today.

use crate::{
    VOCABULARIES,
    table::{SLOT_COUNT, iris, slot, table},
};

/// Two pairs of names of OWL 2. Those of a pair end in the same 16 bytes, and those of the second have the same length too.
const ALIKE: [&str; 4] = [
    "http://www.w3.org/2002/07/owl#FunctionalProperty",
    "http://www.w3.org/2002/07/owl#InverseFunctionalProperty",
    "http://www.w3.org/2002/07/owl#minQualifiedCardinality",
    "http://www.w3.org/2002/07/owl#maxQualifiedCardinality",
];

/// Checks that each IRI is found in its slot.
fn check(iris: &[String]) {
    let (multipliers, slots) = table(iris).unwrap();
    assert_eq!(slots.len(), SLOT_COUNT);
    for (index, iri) in iris.iter().enumerate() {
        assert_eq!(usize::from(slots[slot(iri, multipliers).unwrap()]), index, "{iri}");
    }
}

#[test]
fn there_is_room_for_as_many_iris_as_indexes_exist() {
    let mut all = iris(&VOCABULARIES);
    all.extend(ALIKE.map(String::from));
    let more = 256 - all.len();
    // Names that differ in one digit, which is as alike as the names of a vocabulary get.
    all.extend((0..more).map(|number| format!("http://www.w3.org/2004/02/skos/core#property{number:03}")));
    assert_eq!(all.len(), 256);
    check(&all);
}

#[test]
fn names_with_the_same_end_are_told_apart_by_what_stands_before_it() {
    check(&ALIKE.map(String::from));
}

#[test]
fn the_search_ends_if_two_iris_cannot_be_told_apart() {
    let same_end = [
        "http://example.com/a/languageOfTheWholeTextAsALanguageTag",
        "http://example.com/b/languageOfTheWholeTextAsALanguageTag",
    ]
    .map(String::from);
    assert_eq!(table(&same_end), None);
    assert_eq!(table(&[String::from("http://example.com/31-character")]), None);
    let too_many: Vec<String> = (0..257).map(|number| format!("http://example.com/vocabulary#{number}")).collect();
    assert_eq!(table(&too_many), None);
}
