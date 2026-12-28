//! Tests of the limits, of the seeds of the hash and of the starts of ids, which the public API cannot reach.

mod foreign;
mod model;
mod program;

use crate::{
    BlankScope,
    Dataset,
    Dictionary,
    LanguageTag,
    Remap,
    TermError,
    TermErrorKind,
    TermId,
    TermKind,
    Triple,
    dictionary::{
        growth::MOST_BYTES,
        hashing::Hashing,
        limit::{Full, Limit},
        numbering::Numbering,
    },
    vocab::{rdf, xsd},
};
use alloc::{format, vec::Vec};

impl Dictionary {
    /// An empty dictionary with these ids.
    pub(crate) fn with_numbering(numbering: Numbering) -> Dictionary {
        Dictionary {
            numbering,
            ..Dictionary::new()
        }
    }
}

/// A dictionary that a test can fill.
fn limited(terms: u32, bytes: usize) -> Dictionary {
    Dictionary {
        limit: Limit::new(terms, bytes),
        ..Dictionary::new()
    }
}

/// Whether a result is the error of a full dictionary.
fn is_full<T>(result: Result<T, TermError>) -> bool {
    result.is_err_and(|error| error.kind() == TermErrorKind::Capacity)
}

#[test]
fn each_kind_stops_at_its_number_of_terms() {
    let mut dictionary = limited(2, 1000);
    let iris = ["http://e/a", "http://e/b"].map(|iri| dictionary.iri(iri).unwrap());
    let literals = ["a", "b"].map(|text| dictionary.literal(text, xsd::STRING).unwrap());
    let blanks = [(); 2].map(|()| dictionary.fresh_blank().unwrap());
    assert!(is_full(dictionary.iri("http://e/c")));
    assert!(is_full(dictionary.literal("c", xsd::STRING)));
    assert!(is_full(dictionary.lang_literal("a", LanguageTag::new("en").unwrap())));
    assert!(is_full(dictionary.fresh_blank()));
    // What is here is still found, and nothing was added.
    assert_eq!(dictionary.iri("http://e/a").unwrap(), iris[0]);
    assert_eq!(dictionary.literal("b", xsd::STRING).unwrap(), literals[1]);
    assert!(blanks.into_iter().all(|blank| dictionary.resolve(blank).is_some()));
    assert_eq!(dictionary.iri("http://www.w3.org/2001/XMLSchema#string").unwrap(), xsd::STRING);
    assert_eq!(dictionary.len(), 6);
}

#[test]
fn the_last_id_of_each_kind_is_given_and_no_other_kind_follows() {
    // The docs of `Dictionary` give this number.
    assert_eq!(Numbering::MOST_TERMS, 268_435_200);
    let last = Numbering::MOST_TERMS - 1;
    assert_eq!(Limit::MOST.next_index(last as usize), Ok(last));
    assert_eq!(Limit::MOST.next_index(last as usize + 1), Err(Full));
    let mut dictionary = Dictionary {
        blanks: last,
        ..Dictionary::new()
    };
    assert_eq!(dictionary.fresh_blank().map(TermId::kind), Ok(TermKind::Blank));
    assert!(is_full(dictionary.fresh_blank()));
    assert!(is_full(dictionary.blank(&mut BlankScope::new(), "a")));
}

#[test]
fn the_last_byte_of_an_arena_can_be_used() {
    let most = MOST_BYTES.min(u32::MAX as usize);
    assert_eq!(Limit::MOST.end_of_text(most - 1, 1).map(|end| end as usize), Ok(most));
    assert_eq!(Limit::MOST.end_of_text(most, 1), Err(Full));
    assert_eq!(Limit::MOST.end_of_text(most, usize::MAX), Err(Full));
}

#[test]
fn each_kind_stops_at_its_number_of_bytes() {
    let mut dictionary = limited(100, 10);
    assert!(dictionary.iri("http://e/a").is_ok());
    assert!(is_full(dictionary.iri("a:")));
    assert!(dictionary.literal("0123456789", xsd::STRING).is_ok());
    assert!(is_full(dictionary.literal("0", xsd::STRING)));
    // A text without bytes takes none.
    assert!(dictionary.literal("", xsd::STRING).is_ok());
    assert!(is_full(dictionary.lang_literal("", LanguageTag::new("x-12345678-9").unwrap())));
}

#[test]
fn a_label_that_does_not_fit_is_refused() {
    let mut dictionary = limited(100, 3);
    let mut scope = BlankScope::new();
    let node = dictionary.blank(&mut scope, "ab").unwrap();
    assert!(is_full(dictionary.blank(&mut scope, "cd")));
    assert_eq!((scope.len(), dictionary.len()), (1, 1));
    assert_eq!(dictionary.blank(&mut scope, "ab").unwrap(), node);
}

#[test]
fn labels_that_do_not_all_fit_into_a_scope_are_an_error() {
    let mut dictionary = Dictionary::new();
    let nodes = [(); 3].map(|()| dictionary.fresh_blank().unwrap());
    let labels = || nodes.into_iter().zip(["a", "bc", "d"]).collect();
    let scope = BlankScope::from_ordered(labels(), Limit::new(3, 4)).unwrap();
    assert_eq!(scope.iter().collect::<Vec<_>>(), labels());
    for limit in [Limit::new(2, 4), Limit::new(3, 3)] {
        assert_eq!(BlankScope::from_ordered(labels(), limit).map(|scope| scope.len()), Err(Full));
    }
}

#[test]
fn a_dictionary_that_does_not_fit_is_not_merged() {
    let mut other = Dictionary::new();
    for number in 0..4 {
        other.literal(&format!("{number}"), xsd::INTEGER).unwrap();
    }
    assert!(is_full(limited(3, 100).merge(&other)));
    assert!(limited(4, 100).merge(&other).is_ok());
}

#[test]
fn quads_whose_terms_do_not_all_fit_are_refused() {
    let mut other = Dictionary::new();
    let subject = other.iri("http://e/s").unwrap();
    let mut quads = Dataset::new();
    for number in 0..4 {
        let value = other.literal(&format!("{number}"), xsd::INTEGER).unwrap();
        quads.insert(Triple::new(subject, rdf::VALUE, value).unwrap());
    }
    assert!(is_full(limited(3, 100).merge_quads(quads.view(&other))));
    let (moved, _) = limited(4, 100).merge_quads(quads.view(&other)).unwrap();
    assert_eq!(moved.len(), 4);
}

#[test]
fn blank_nodes_that_do_not_all_fit_are_not_added() {
    let (mut other, mut other_scope) = (Dictionary::new(), BlankScope::new());
    for label in ["a", "b", "c"] {
        other.blank(&mut other_scope, label).unwrap();
        other.fresh_blank().unwrap();
    }
    let (mut dictionary, mut scope) = (limited(7, 100), BlankScope::new());
    for label in ["b", "x"] {
        dictionary.blank(&mut scope, label).unwrap();
    }
    assert!(is_full(dictionary.merge(&other)));
    assert!(is_full(dictionary.merge_part(&mut BlankScope::new(), &other, &other_scope)));
    assert_eq!((dictionary.len(), scope.len()), (2, 2));
    // One of the six is here already, so the other five fit.
    assert!(dictionary.merge_part(&mut scope, &other, &other_scope).is_ok());
    assert_eq!((dictionary.len(), scope.len()), (7, 4));
    assert!(is_full(dictionary.fresh_blank()));
}

/// How many terms of each kind the series of calls below adds, fewer under Miri because it is slow.
const CALLS: u32 = if cfg!(miri) { 30 } else { 500 };

/// The kind of a term and its number in a dictionary, or `None` in place of the number of a built-in IRI.
fn place(dictionary: &Dictionary, id: TermId) -> (TermKind, Option<u32>) {
    (id.kind(), dictionary.numbering.number(id))
}

/// The places that a fixed series of calls gives under these seeds, also after leaving out terms.
fn places_under(hashing: Hashing) -> Vec<(TermKind, Option<u32>)> {
    let mut dictionary = Dictionary { hashing, ..Dictionary::new() };
    let mut ids = Vec::new();
    for number in 0..CALLS {
        ids.push(dictionary.iri(&format!("http://example.com/{}", number % 300)).unwrap());
        ids.push(dictionary.literal(&format!("{}", number % 200), xsd::INTEGER).unwrap());
        ids.push(
            dictionary
                .lang_literal("text", LanguageTag::new(&format!("x-{}", number % 100)).unwrap())
                .unwrap(),
        );
        ids.push(dictionary.fresh_blank().unwrap());
    }
    let (smaller, compacted) = dictionary.compact(ids.iter().copied().step_by(3)).unwrap();
    let moved = ids.iter().filter_map(|id| compacted.term(*id)).map(|id| place(&smaller, id));
    ids.iter().map(|id| place(&dictionary, *id)).chain(moved).collect()
}

#[test]
fn places_do_not_depend_on_the_seeds() {
    let expected = places_under(Hashing::seeded(0, 0));
    for seed in 1..5 {
        assert_eq!(places_under(Hashing::seeded(seed, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15))), expected);
    }
    assert_eq!(places_under(Hashing::default()), expected);
}

/// The numbers are the same with and without the feature `std`, whose seeds and starts differ.
#[test]
fn places_follow_the_order_of_the_calls() {
    let mut dictionary = Dictionary::new();
    let mut scope = BlankScope::new();
    let ids = [
        dictionary.iri("http://e/b").unwrap(),
        dictionary.iri("http://e/a").unwrap(),
        dictionary.iri("http://e/b").unwrap(),
        dictionary.blank(&mut scope, "z").unwrap(),
        dictionary.fresh_blank().unwrap(),
        dictionary.literal("1", xsd::INTEGER).unwrap(),
        dictionary.lang_literal("1", LanguageTag::new("en").unwrap()).unwrap(),
        rdf::TYPE,
    ];
    let expected = [
        (TermKind::Iri, Some(0)),
        (TermKind::Iri, Some(1)),
        (TermKind::Iri, Some(0)),
        (TermKind::Blank, Some(0)),
        (TermKind::Blank, Some(1)),
        (TermKind::Literal, Some(0)),
        (TermKind::Literal, Some(1)),
        (TermKind::Iri, None),
    ];
    assert_eq!(ids.map(|id| place(&dictionary, id)), expected);
}

/// The places, and the order of every iterator, that merging gives when each side hashes with these seeds.
fn merged_places_under(hashing: &Hashing) -> Vec<(TermKind, Option<u32>)> {
    let mut parts = [1, 2].map(|step| {
        let dictionary = Dictionary {
            hashing: hashing.clone(),
            ..Dictionary::new()
        };
        (step, dictionary, BlankScope::new())
    });
    for (step, dictionary, scope) in &mut parts {
        for number in 0..100 {
            dictionary.iri(&format!("http://example.com/{}", number * *step)).unwrap();
            let tag = format!("x-{step}");
            dictionary.lang_literal(&format!("{number}"), LanguageTag::new(&tag).unwrap()).unwrap();
            dictionary.blank(scope, &format!("b{}", number * *step)).unwrap();
            dictionary.fresh_blank().unwrap();
        }
    }
    let [(_, mut whole, mut labels), (_, part, part_labels)] = parts;
    let joined = whole.merge_part(&mut labels, &part, &part_labels).unwrap();
    let merged = whole.merge(&part).unwrap();
    let old: Vec<TermId> = (0..100)
        .filter_map(|number| part.numbering.id(TermKind::Iri, number))
        .chain((0..part.blanks).filter_map(|number| part.numbering.id(TermKind::Blank, number)))
        .collect();
    let moved = |ids: &Remap| old.iter().map(|id| ids.term(*id).unwrap()).collect::<Vec<_>>();
    let labelled = |scope: &BlankScope| scope.iter().map(|(node, _)| node).collect::<Vec<_>>();
    let ids = [
        moved(&joined),
        moved(&merged),
        labelled(&labels),
        labelled(&merged.blank_scope(&part_labels).unwrap()),
    ]
    .concat();
    ids.into_iter().map(|id| place(&whole, id)).collect()
}

#[test]
fn merged_places_do_not_depend_on_the_seeds() {
    let expected = merged_places_under(&Hashing::seeded(0, 0));
    for seed in 1..5 {
        assert_eq!(merged_places_under(&Hashing::seeded(seed, !seed)), expected);
    }
}

#[test]
fn a_merge_joins_no_two_nodes() {
    let (mut other, mut scope) = (Dictionary::new(), BlankScope::new());
    let nodes = [
        other.blank(&mut scope, "a").unwrap(),
        other.fresh_blank().unwrap(),
        other.blank(&mut scope, "b").unwrap(),
        other.fresh_blank().unwrap(),
    ];
    let mut dictionary = Dictionary::new();
    let here = dictionary.fresh_blank().unwrap();
    let merged = dictionary.merge(&other).unwrap();
    let joined = dictionary.merge_part(&mut BlankScope::new(), &other, &scope).unwrap();
    let mut moved: Vec<TermId> = [merged, joined]
        .iter()
        .flat_map(|ids| nodes.map(|node| ids.term(node).unwrap()))
        .chain([here])
        .collect();
    moved.sort_unstable();
    moved.dedup();
    assert_eq!(moved.len(), 9);
}

/// The number of different hashes.
fn distinct(hashes: impl IntoIterator<Item = u64>) -> usize {
    let mut hashes: Vec<u64> = hashes.into_iter().collect();
    hashes.sort_unstable();
    hashes.dedup();
    hashes.len()
}

#[test]
fn keys_that_differ_in_one_part_have_hashes_of_their_own() {
    let hashing = Hashing::seeded(1, 2);
    let texts = ["", "a", "b", "aa"];
    let literals = (0..100).flat_map(|number| texts.map(|text| hashing.numbered_text(Some((text, number)))));
    assert_eq!(distinct(literals), 400);
    assert_eq!(distinct(texts.map(|text| hashing.text(Some(text)))), 4);
}

#[test]
fn both_seeds_change_the_hash() {
    let seeds = [(1, 1), (1, 2), (2, 1), (2, 2)];
    assert_eq!(
        distinct(seeds.map(|(keys, start)| Hashing::seeded(keys, start).text(Some("http://example.com/")))),
        4
    );
    assert_eq!(
        distinct(seeds.map(|(keys, start)| Hashing::seeded(keys, start).numbered_text(Some(("text", 7))))),
        4
    );
}

#[cfg(feature = "std")]
#[test]
fn every_dictionary_and_every_scope_has_seeds_of_its_own() {
    let dictionaries = [(); 8].map(|()| Dictionary::new().hashing);
    let scopes = [(); 8].map(|()| BlankScope::new().into_hashing());
    let hashings: Vec<Hashing> = dictionaries.into_iter().chain(scopes).collect();
    assert_eq!(distinct(hashings.iter().map(|hashing| hashing.seeds().0)), 16);
    assert_eq!(distinct(hashings.iter().map(|hashing| hashing.seeds().1)), 16);
}

#[test]
fn debug_shows_neither_terms_nor_seeds() {
    let mut dictionary = Dictionary::new();
    dictionary.literal("secret", xsd::STRING).unwrap();
    assert_eq!(format!("{dictionary:?}"), "Dictionary { terms: 1, .. }");
    assert_eq!(format!("{:?}", Hashing::seeded(1, 2)), "Hashing { .. }");
}
