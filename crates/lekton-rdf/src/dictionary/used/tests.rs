//! Small and large parts of a dictionary, which are found in two ways that have to agree.

use crate::{
    Dictionary,
    LanguageTag,
    TermId,
    TermKind,
    dictionary::used::{PASS_COST, UsedTerms},
    vocab::xsd,
};
use proptest::{collection::vec, prelude::*};
use std::{collections::BTreeSet, format, vec::Vec};

/// How many terms the dictionary has of each of four sorts.
const ROUNDS: u32 = if cfg!(miri) { 20 } else { 200 };

/// A dictionary with IRIs, nodes, and literals with and without a datatype of their own, and the ids in the order of the calls.
fn filled() -> (Dictionary, Vec<TermId>) {
    let mut dictionary = Dictionary::new();
    let mut ids = Vec::new();
    for number in 0..ROUNDS {
        let datatype = dictionary.iri(&format!("http://example.com/{number}")).unwrap();
        ids.push(datatype);
        ids.push(dictionary.fresh_blank().unwrap());
        ids.push(dictionary.literal("text", datatype).unwrap());
        ids.push(dictionary.lang_literal(&format!("{number}"), LanguageTag::new("en").unwrap()).unwrap());
    }
    (dictionary, ids)
}

/// The terms and their datatypes, as a plain set finds them.
fn expected(dictionary: &Dictionary, live: &[TermId]) -> Vec<TermId> {
    let datatypes = live.iter().filter_map(|id| Some(dictionary.resolve(*id)?.as_literal()?.datatype()));
    let all: BTreeSet<TermId> = live.iter().copied().chain(datatypes).collect();
    all.into_iter().filter(|id| !id.is_built_in() && dictionary.resolve(*id).is_some()).collect()
}

/// Checks which terms are found, and that each has a new id under which it reads the same.
fn check(dictionary: &Dictionary, ids: &[TermId], live: &[TermId]) {
    let expected = expected(dictionary, live);
    assert_eq!(UsedTerms::new(dictionary, live.iter().copied()).iter().collect::<Vec<_>>(), expected);
    let (smaller, moved) = dictionary.compact(live.iter().copied()).unwrap();
    assert_eq!(smaller.len(), expected.len());
    for id in ids {
        let new = moved.term(*id);
        assert_eq!(new.is_some(), expected.contains(id));
        if let Some(new) = new.filter(|new| new.kind() != TermKind::Blank) {
            assert_eq!(format!("{}", new.display(&smaller)), format!("{}", id.display(dictionary)));
        }
    }
    let nodes: BTreeSet<TermId> = ids.iter().filter(|id| id.is_blank()).filter_map(|id| moved.term(*id)).collect();
    assert_eq!(nodes.len(), expected.iter().filter(|id| id.is_blank()).count());
}

#[test]
fn parts_on_both_sides_of_the_limit_are_found_alike() {
    let (dictionary, ids) = filled();
    let limit = ids.len() / PASS_COST;
    assert!(dictionary.is_small_part(limit - 1) && !dictionary.is_small_part(limit));
    for count in [0, 1, limit - 1, limit, limit + 1, ids.len()] {
        check(&dictionary, &ids, &ids[..count]);
        check(&dictionary, &ids, &ids[ids.len() - count..]);
    }
}

#[test]
fn an_unknown_and_a_built_in_term_are_left_out_of_a_small_part() {
    let (dictionary, ids) = filled();
    let mut elsewhere = dictionary.clone();
    let foreign = elsewhere.iri("http://example.com/foreign").unwrap();
    check(&dictionary, &ids, &[foreign, xsd::INTEGER, ids[1], ids[1]]);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 2 } else { 256 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_part_has_its_terms_and_no_others(places in vec(0..ROUNDS as usize * 4, 0..120)) {
        let (dictionary, ids) = filled();
        let live: Vec<TermId> = places.into_iter().map(|place| ids[place]).collect();
        check(&dictionary, &ids, &live);
    }
}
