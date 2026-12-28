//! What a canonicalization gives.

use lekton_canon::{CanonErrorKind, HashAlgorithm, Options, canonicalize};
use lekton_nquads::{parse, parse_into};
use lekton_rdf::{Dataset, Dictionary, Document, GraphName, Quad, Triple, vocab};
use std::error::Error;

/// Two statements that hold every kind of term.
const TEXT: &str = "_:b <http://example.com/p> \"tab\\t and \\u00e9\"@en-GB _:g .\n\
                    _:a <http://example.com/p> _:b .\n";

#[test]
fn the_text_is_sorted_canonical_n_quads() {
    let canonical = canonicalize(&parse(TEXT).unwrap()).unwrap();
    let lines: Vec<&str> = canonical.as_str().split_inclusive('\n').collect();
    assert!(lines.is_sorted());
    assert_eq!(lines.len(), 2);
    assert!(canonical.as_str().contains("\"tab\\t and \u{e9}\"@en-gb"));
    assert_eq!(canonical.to_string(), canonical.as_str());
    assert_eq!(AsRef::<str>::as_ref(&canonical), canonical.as_str());
    assert_eq!(canonical.clone().into_string(), canonical.as_str());
}

#[test]
fn each_blank_node_has_one_label() {
    let mut document = parse(TEXT).unwrap();
    let unused = document.fresh_blank().unwrap();
    let canonical = canonicalize(&document).unwrap();
    let labels: Vec<&str> = canonical.labels().map(|(_, label)| label).collect();
    assert_eq!(labels, ["c14n0", "c14n1", "c14n2"]);
    for (blank, label) in canonical.labels() {
        assert_eq!(canonical.label(blank), Some(label));
        assert!(document.blank_scope().label(blank).is_some());
        assert!(canonical.as_str().contains(&format!("_:{label} ")));
    }
    assert_eq!(canonical.label(unused), None);
    assert_eq!(canonical.label(vocab::rdf::TYPE), None);
}

#[test]
fn labels_go_past_ten() {
    let lines: Vec<String> = (0..12).map(|node| format!("_:n{node} <http://example.com/p> \"{node}\" .\n")).collect();
    let canonical = canonicalize(&parse(&lines.concat()).unwrap()).unwrap();
    let labels: Vec<String> = canonical.labels().map(|(_, label)| label.to_owned()).collect();
    assert_eq!(labels, (0..12).map(|number| format!("c14n{number}")).collect::<Vec<String>>());
    let mut left = canonical.labels();
    assert_eq!(left.len(), 12);
    left.next();
    assert_eq!((left.len(), left.size_hint()), (11, (11, Some(11))));
    assert_eq!(format!("{left:?}"), "Labels { left: 11, .. }");
}

#[test]
fn the_hash_is_that_of_the_text_with_the_function_of_the_run() {
    let document = parse("_:someone <http://xmlns.com/foaf/0.1/name> \"Alice\" .").unwrap();
    // The outputs of `shasum` for the line with the label `c14n0`.
    for (algorithm, length, start) in [
        (HashAlgorithm::Sha256, 32, "523c5f789eac12451c68336c7922dc41"),
        (HashAlgorithm::Sha384, 48, "1f466853908c5d61b91a83290a40f985"),
        (HashAlgorithm::Sha512, 64, "729f98dc1bac7acb7ebe7fff9b28b017"),
    ] {
        let hash = Options::new().hash_algorithm(algorithm).canonicalize(&document).unwrap().hash();
        assert_eq!(hash.algorithm(), algorithm);
        assert_eq!(hash.as_bytes().len(), length);
        assert_eq!(hash.as_bytes(), AsRef::<[u8]>::as_ref(&hash));
        assert_eq!(hash.to_string().len(), 2 * length);
        assert!(hash.to_string().starts_with(start), "{hash}");
        assert!(format!("{hash:?}").contains(&hash.to_string()));
    }
}

#[test]
fn hashes_of_one_function_sort_as_their_digits_do() {
    for algorithm in [HashAlgorithm::Sha256, HashAlgorithm::Sha384, HashAlgorithm::Sha512] {
        let options = Options::new().hash_algorithm(algorithm);
        let hash_of = |name: u8| {
            let document = parse(&format!("_:a <http://example.com/p> \"{name}\" .")).unwrap();
            options.canonicalize(&document).unwrap().hash()
        };
        let mut hashes: Vec<_> = (0..16).map(hash_of).collect();
        let unsorted = hashes.clone();
        hashes.sort_unstable();
        assert_ne!(hashes, unsorted);
        assert!(hashes.iter().map(ToString::to_string).is_sorted());
        assert!(hashes.windows(2).all(|pair| pair[0] < pair[1]));
    }
}

#[test]
fn a_hash_is_compared_with_a_stored_one() {
    let document = parse("_:someone <http://xmlns.com/foaf/0.1/name> \"Alice\" .").unwrap();
    for (algorithm, length) in [(HashAlgorithm::Sha256, 32), (HashAlgorithm::Sha384, 48), (HashAlgorithm::Sha512, 64)] {
        let hash = Options::new().hash_algorithm(algorithm).canonicalize(&document).unwrap().hash();
        let mut stored = hash.as_bytes().to_vec();
        assert!(hash == *stored);
        assert!(hash == stored.as_slice());
        assert!(hash != [0; 32]);
        assert_eq!(<[u8; 32]>::try_from(stored.as_slice()).is_ok_and(|stored| hash == stored), length == 32);
        assert!(hash != stored[1..]);
        stored[length - 1] ^= 1;
        assert!(hash != *stored && hash != stored.as_slice());

        let text = hash.to_string();
        assert!(hash.matches_hex(&text));
        assert!(hash.matches_hex(&text.to_ascii_uppercase()));
        let mut shorter = text.clone();
        shorter.pop();
        for other in ["", &shorter, &format!("{text}0"), &format!("0x{text}"), &format!("{shorter}g")] {
            assert!(!hash.matches_hex(other), "{other}");
        }
        assert_eq!(format!("{hash:x}"), text);
        assert_eq!(format!("{hash:#x}"), format!("0x{text}"));
        assert_eq!(format!("{hash:#0width$x}", width = 2 * length + 4), format!("0x00{text}"));
    }
}

#[test]
fn debug_output_does_not_hold_the_dataset() {
    let text = "_:someone <http://xmlns.com/foaf/0.1/name> \"Alice\" .\n_:other <http://xmlns.com/foaf/0.1/name> \"Bob\" .";
    let canonical = canonicalize(&parse(text).unwrap()).unwrap();
    let bytes = canonical.as_str().len();
    assert_eq!(
        format!("{canonical:?}"),
        format!("Canonical {{ algorithm: Sha256, bytes: {bytes}, labels: 2 }}")
    );
}

#[test]
fn an_empty_dataset_has_an_empty_text() {
    let canonical = canonicalize(&Document::new()).unwrap();
    assert_eq!((canonical.as_str(), canonical.labels().count()), ("", 0));
}

#[test]
fn datasets_that_share_a_dictionary_are_canonicalized_alone() {
    let mut dictionary = Dictionary::new();
    let first = parse_into(TEXT, &mut dictionary).unwrap();
    let second = parse_into(&TEXT.replace("_:a", "_:z"), &mut dictionary).unwrap();
    let forms = [&first, &second].map(|dataset| canonicalize(dataset.view(&dictionary)).unwrap().into_string());
    assert_eq!(forms[0], forms[1]);
    assert_eq!(forms[0], canonicalize(&parse(TEXT).unwrap()).unwrap().as_str());
}

#[test]
fn a_term_of_another_dictionary_is_refused_in_every_position() {
    let mut document = Document::new();
    let known = document.iri("http://example.com/known").unwrap();
    let (dictionary, ..) = document.into_parts();
    let mut other = dictionary.clone();
    let iri = other.iri("http://example.com/unknown").unwrap();
    let blank = other.fresh_blank().unwrap();
    let literal = other.literal("unknown", vocab::xsd::STRING).unwrap();
    for (quad, unknown) in [
        (Quad::new(iri, known, known, GraphName::Default), iri),
        (Quad::new(blank, known, known, GraphName::Default), blank),
        (Quad::new(known, iri, known, GraphName::Default), iri),
        (Quad::new(known, known, literal, GraphName::Default), literal),
        (Quad::new(known, known, known, GraphName::Named(blank)), blank),
    ] {
        let dataset: Dataset = [Triple::new(known, known, known).unwrap().into(), quad.unwrap()].into_iter().collect();
        let error = canonicalize(dataset.view(&dictionary)).unwrap_err();
        assert_eq!((error.kind(), error.term()), (CanonErrorKind::UnknownTerm, Some(unknown)));
        assert_eq!(error.budget(), None);
        assert_eq!(error.to_string(), "the dataset has a term that is not in its dictionary");
        assert!(error.source().is_none());
    }
}
