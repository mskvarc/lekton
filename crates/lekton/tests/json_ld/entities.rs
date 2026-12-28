//! NGSI-LD entities that are converted, canonicalized and hashed, as a program that signs them does.

use crate::conversion::{expand, to_document};
use jsonld::{
    FsLoader,
    IriBuf,
    Options,
    RemoteDocument,
    RemoteDocumentReference,
    rdfx::generator,
    syntax::{self, Parse},
};
use lekton::{
    canon,
    rdf::{Dictionary, Document, iso},
};
use lekton_oracles::suite::root;
use serde_json::Value;
use std::fs;

/// Each entity with the number of its quads and the SHA-256 of its canonical form, which another implementation of RDFC-1.0
/// computed.
const ENTITIES: [(&str, usize, &str); 3] = [
    ("building", 29, "4bef0dccd2e0beb78d894ec2ec1f01d19e47255b337fce8b4e5709758d0e39dd"),
    ("junction", 15, "1133b61b37c00e2004ffc4d6a000841659e8b0996ccca98990cdac0ecaff24b9"),
    ("room", 28, "e8ff223a1a7454a8f62a963257a88330fffef445a9ab4d6e03db9a6ed97c6e92"),
];

/// The text of an entity.
fn read(name: &str) -> anyhow::Result<String> {
    Ok(fs::read_to_string(root().join("ngsi-ld/entities").join(name).with_extension("jsonld"))?)
}

/// Converts an entity to RDF. The labels of its blank nodes come from `blanks`.
fn convert(text: &str, blanks: generator::Blank) -> anyhow::Result<Document> {
    let mut loader = FsLoader::new();
    loader.mount(IriBuf::new("https://uri.etsi.org/ngsi-ld/v1/")?, root().join("ngsi-ld"));
    let (json, _) = syntax::Value::parse_str(text)?;
    let input = RemoteDocumentReference::Loaded(RemoteDocument::new(None, None, json));
    to_document(&mut expand(&input, blanks, &loader, Options::default())?)
}

/// The hash of an entity in hexadecimal digits.
fn hash(text: &str) -> anyhow::Result<String> {
    Ok(canon::canonicalize(&convert(text, generator::Blank::new())?)?.hash().to_string())
}

/// JSON with the keys of every object in descending order and no white space.
fn descending(value: &Value) -> String {
    match value {
        Value::Object(members) => {
            let mut members: Vec<(&String, &Value)> = members.iter().collect();
            members.sort_unstable_by_key(|&(key, _)| key);
            let members: Vec<String> = members
                .into_iter()
                .rev()
                .map(|(key, value)| format!("{}:{}", Value::from(key.as_str()), descending(value)))
                .collect();
            format!("{{{}}}", members.join(","))
        }
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(descending).collect();
            format!("[{}]", items.join(","))
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => value.to_string(),
    }
}

#[test]
fn every_entity_has_its_known_hash() {
    for (name, quads, expected) in ENTITIES {
        let document = convert(&read(name).unwrap(), generator::Blank::new()).unwrap();
        let canonical = canon::canonicalize(&document).unwrap();
        assert_eq!(
            (document.dataset().len(), canonical.hash().to_string().as_str()),
            (quads, expected),
            "{name}\n{canonical}"
        );
    }
}

#[test]
fn the_hash_survives_other_white_space() {
    for (name, _, expected) in ENTITIES {
        let text = read(name).unwrap();
        let dense: String = text.lines().map(str::trim).collect();
        let loose = text.replace('\n', "\r\n\n\t ");
        assert!(dense != text && loose != text);
        assert_eq!([hash(&dense).unwrap(), hash(&loose).unwrap()], [expected; 2], "{name}");
    }
}

#[test]
fn the_hash_survives_another_order_of_keys() {
    for (name, _, expected) in ENTITIES {
        let text = read(name).unwrap();
        let reordered = descending(&serde_json::from_str(&text).unwrap());
        assert!(reordered.find("\"type\"") < reordered.find("\"id\""));
        assert_eq!(hash(&reordered).unwrap(), expected, "{name}");
    }
}

#[test]
fn the_hash_survives_other_labels_of_blank_nodes() {
    for (name, _, expected) in ENTITIES {
        let text = read(name).unwrap().replace("_:north", "_:z").replace("_:south", "_:a");
        let document = convert(&text, generator::Blank::new_full("node", 40).unwrap()).unwrap();
        assert!(document.blank_scope().iter().all(|(_, label)| label.starts_with("node4")));
        assert_eq!(canon::canonicalize(&document).unwrap().hash().to_string(), expected, "{name}");
    }
}

#[test]
fn the_hash_is_the_same_in_a_dictionary_that_entities_share() {
    let mut dictionary = Dictionary::new();
    for (name, _, expected) in ENTITIES {
        let document = convert(&read(name).unwrap(), generator::Blank::new()).unwrap();
        let ids = dictionary.merge(document.dictionary()).unwrap();
        let dataset = ids.dataset(document.dataset()).unwrap();
        let shared = dataset.view(&dictionary);
        assert!(iso::isomorphic(&document, shared).unwrap());
        assert_eq!(canon::canonicalize(shared).unwrap().hash().to_string(), expected, "{name}");
    }
}

#[test]
fn a_change_of_the_entity_changes_the_hash() {
    let changes = [
        ("building", "3", "4"),
        ("building", "14.5, 46.25", "46.25, 14.5"),
        (
            "junction",
            "\"value\": \"red\",\n        \"partner\": { \"id\": \"_:north\" }",
            "\"value\": \"red\",\n        \"partner\": { \"id\": \"_:south\" }",
        ),
        ("room", "Device:7", "Device:8"),
    ];
    for (name, from, to) in changes {
        let text = read(name).unwrap();
        let edited = text.replacen(from, to, 1);
        assert_ne!(text, edited, "{name}");
        assert_ne!(hash(&text).unwrap(), hash(&edited).unwrap(), "{name}: {from}");
    }
}
