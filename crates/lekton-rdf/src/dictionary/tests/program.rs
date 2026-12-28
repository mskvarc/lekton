//! Random programs that mix every operation of several dictionaries, compared with a plain model.
//!
//! In the model each blank node has a number of its own, so that a node that was joined with another or split in two shows.

use crate::{BlankScope, Dictionary, LanguageTag, Remap, TermId, TermRef, dictionary::tests::place, vocab::rdf};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::mem;
use proptest::{collection::vec, prelude::*, sample::select};
use std::collections::{HashMap, HashSet};

/// A term as the model keeps it.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Term {
    /// An IRI that is not built in.
    Iri(String),
    /// A lexical form and a datatype.
    Typed(String, String),
    /// A lexical form and a tag in lowercase.
    Tagged(String, String),
    /// A blank node by its number.
    Node(usize),
}

/// One step of a program. The numbers choose among what is there.
#[derive(Clone, Debug)]
enum Step {
    /// Adds an IRI.
    Iri(String),
    /// Adds a literal with a datatype.
    Typed(String, String),
    /// Adds a literal with a language tag.
    Tagged(String, String),
    /// Asks for the node of a label.
    Labelled(String),
    /// Adds a node without a label.
    Fresh,
    /// Merges the other dictionary and goes on with its scope.
    Merge,
    /// Joins the other dictionary as a part of the same document.
    MergePart,
    /// Keeps the terms whose id has this remainder when divided by three, and what they refer to.
    Compact(u32),
    /// Gives back the free room.
    Shrink,
    /// Changes places with the other dictionary.
    Swap,
}

/// A dictionary and the scope of one document, beside their model.
#[derive(Clone)]
struct World {
    /// The dictionary.
    dictionary: Dictionary,
    /// The labels.
    scope: BlankScope,
    /// The id of each term.
    ids: HashMap<Term, TermId>,
    /// The number of the node of each label.
    labels: HashMap<String, usize>,
}

/// Texts that are an IRI, a lexical form, a tag or a label at once, so that a mix-up of two kinds shows.
const TEXTS: [&str; 8] = ["a:b", "a:", "en", "de-AT", "", "a:b.c", "\u{E9}\0", "a:bb"];

/// The IRIs among them, and one that is built in.
const IRIS: [&str; 5] = ["a:b", "a:", "a:b.c", "a:bb", "http://www.w3.org/2001/XMLSchema#string"];

impl World {
    /// Nothing at all.
    fn new() -> World {
        World {
            dictionary: Dictionary::new(),
            scope: BlankScope::new(),
            ids: HashMap::new(),
            labels: HashMap::new(),
        }
    }

    /// Notes the id of a term, which is the known one or one that no other term has.
    fn learn(&mut self, term: Term, id: TermId) {
        if Dictionary::new().resolve(id).is_some() {
            return;
        }
        let is_used = self.ids.values().any(|known| *known == id);
        match self.ids.get(&term) {
            Some(known) => assert_eq!(*known, id, "{term:?}"),
            None => assert!(!is_used, "{term:?} got the id {id:?} of another term"),
        }
        self.ids.insert(term, id);
    }

    /// Adds an IRI.
    fn iri(&mut self, iri: &str) -> TermId {
        let id = self.dictionary.iri(iri).unwrap();
        self.learn(Term::Iri(iri.to_string()), id);
        id
    }

    /// Takes over the terms of another world. `known` holds the numbers here of nodes that were joined.
    fn take(&mut self, other: &World, ids: &Remap, known: &HashMap<usize, usize>, count: &mut usize) -> HashMap<usize, usize> {
        let mut numbers = HashMap::new();
        for (term, old) in &other.ids {
            let term = if let Term::Node(number) = term {
                let new = known.get(number).copied().unwrap_or_else(|| next(count));
                numbers.insert(*number, new);
                Term::Node(new)
            } else {
                term.clone()
            };
            self.learn(term, ids.term(*old).unwrap());
        }
        numbers
    }

    /// Checks every term and every label.
    fn check(&self) {
        assert_eq!(self.dictionary.len(), self.ids.len());
        for (term, id) in &self.ids {
            match (term, self.dictionary.resolve(*id).unwrap()) {
                (Term::Iri(text), TermRef::Iri(iri)) => assert_eq!(iri, text.as_str()),
                (Term::Typed(lexical, datatype), TermRef::Literal(literal)) => {
                    assert_eq!((literal.lexical(), literal.language()), (lexical.as_str(), None));
                    let found = self.dictionary.resolve(literal.datatype()).and_then(TermRef::as_iri).unwrap();
                    assert_eq!(found, datatype.as_str());
                }
                (Term::Tagged(lexical, tag), TermRef::Literal(literal)) => {
                    assert_eq!((literal.lexical(), literal.datatype()), (lexical.as_str(), rdf::LANG_STRING));
                    assert_eq!(literal.language().map(LanguageTag::as_str), Some(tag.as_str()));
                }
                (Term::Node(_), TermRef::Blank(blank)) => assert_eq!(blank.id(), *id),
                (expected, found) => panic!("{found:?} was read back for {expected:?}"),
            }
        }
        assert_eq!(self.scope.len(), self.labels.len());
        for (label, number) in &self.labels {
            let node = self.ids[&Term::Node(*number)];
            assert_eq!((self.scope.get(label), self.scope.label(node)), (Some(node), Some(label.as_str())));
        }
        let nodes: Vec<TermId> = self.scope.iter().map(|(node, _)| node).collect();
        assert!(nodes.is_sorted());
    }
}

/// The next number that no node has.
fn next(count: &mut usize) -> usize {
    *count += 1;
    *count
}

/// Runs one step on `here`.
fn run(step: &Step, here: &mut World, other: &mut World, count: &mut usize) {
    match step {
        Step::Iri(iri) => {
            here.iri(iri);
        }
        Step::Typed(lexical, datatype) => {
            let datatype_id = here.iri(datatype);
            let id = here.dictionary.literal(lexical, datatype_id).unwrap();
            here.learn(Term::Typed(lexical.clone(), datatype.clone()), id);
        }
        Step::Tagged(lexical, tag) => {
            let id = here.dictionary.lang_literal(lexical, LanguageTag::new(tag).unwrap()).unwrap();
            here.learn(Term::Tagged(lexical.clone(), tag.to_ascii_lowercase()), id);
        }
        Step::Labelled(label) => {
            let id = here.dictionary.blank(&mut here.scope, label).unwrap();
            let number = *here.labels.entry(label.clone()).or_insert_with(|| next(count));
            here.learn(Term::Node(number), id);
        }
        Step::Fresh => {
            let id = here.dictionary.fresh_blank().unwrap();
            here.learn(Term::Node(next(count)), id);
        }
        Step::Merge => {
            let ids = here.dictionary.merge(&other.dictionary).unwrap();
            let numbers = here.take(other, &ids, &HashMap::new(), count);
            here.scope = ids.blank_scope(&other.scope).unwrap();
            here.labels = other.labels.iter().map(|(label, number)| (label.clone(), numbers[number])).collect();
        }
        Step::MergePart => {
            let ids = here.dictionary.merge_part(&mut here.scope, &other.dictionary, &other.scope).unwrap();
            let joined = other.labels.iter().map(|(label, number)| {
                let here = *here.labels.entry(label.clone()).or_insert_with(|| next(count));
                (*number, here)
            });
            let joined = joined.collect();
            here.take(other, &ids, &joined, count);
        }
        Step::Compact(remainder) => compact(*remainder, here),
        Step::Shrink => here.dictionary.shrink_to_fit(),
        Step::Swap => mem::swap(here, other),
    }
}

/// Leaves out the terms whose id has another remainder, except the datatypes of the others.
fn compact(remainder: u32, here: &mut World) {
    let numbering = here.dictionary.numbering();
    let is_live = |id: TermId| numbering.number(id).unwrap_or_else(|| id.index()) % 3 == remainder;
    let mut kept: HashSet<Term> = here.ids.iter().filter(|(_, id)| is_live(**id)).map(|(term, _)| term.clone()).collect();
    let datatypes = kept.iter().filter_map(|term| {
        if let Term::Typed(_, datatype) = term {
            Some(Term::Iri(datatype.clone()))
        } else {
            None
        }
    });
    let datatypes: Vec<Term> = datatypes.filter(|datatype| here.ids.contains_key(datatype)).collect();
    kept.extend(datatypes);
    let (dictionary, ids) = here.dictionary.compact(here.ids.values().copied().filter(|id| is_live(*id))).unwrap();
    for (term, old) in &here.ids {
        assert_eq!(ids.term(*old).is_some(), kept.contains(term), "{term:?}");
    }
    let old = mem::take(&mut here.ids);
    here.dictionary = dictionary;
    here.scope = ids.blank_scope(&here.scope).unwrap();
    here.labels.retain(|_, number| kept.contains(&Term::Node(*number)));
    for (term, old) in old {
        if let Some(new) = ids.term(old) {
            here.learn(term, new);
        }
    }
}

/// Steps in which adding a term is as frequent as everything else together.
fn step() -> impl Strategy<Value = Step> {
    let text = || select(&TEXTS[..]).prop_map(String::from);
    let iri = || select(&IRIS[..]).prop_map(String::from);
    prop_oneof![
        2 => iri().prop_map(Step::Iri),
        2 => (text(), iri()).prop_map(|(lexical, datatype)| Step::Typed(lexical, datatype)),
        1 => (text(), select(&["en", "EN", "de-AT", "de"][..])).prop_map(|(lexical, tag)| Step::Tagged(lexical, String::from(tag))),
        3 => select(&["en", "a", "b", "a.b", "\u{E9}"][..]).prop_map(|label| Step::Labelled(String::from(label))),
        1 => Just(Step::Fresh),
        1 => Just(Step::Merge),
        2 => Just(Step::MergePart),
        2 => (0..3_u32).prop_map(Step::Compact),
        1 => Just(Step::Shrink),
        2 => Just(Step::Swap),
    ]
}

/// What a program leaves, as text.
fn result_of(steps: &[Step]) -> String {
    let (mut here, mut other, mut count) = (World::new(), World::new(), 0);
    for step in steps {
        // Merging doubles what is there, so a large dictionary starts again.
        if here.dictionary.len() + other.dictionary.len() > 400 {
            here = World::new();
        }
        run(step, &mut here, &mut other, &mut count);
        here.check();
    }
    let mut terms: Vec<String> = here
        .ids
        .iter()
        .filter(|(term, _)| !matches!(term, Term::Node(_)))
        .map(|(term, id)| format!("{:?} {term:?}", place(&here.dictionary, *id)))
        .collect();
    terms.sort();
    let labels: Vec<_> = here.scope.iter().map(|(node, label)| (place(&here.dictionary, node), label)).collect();
    format!("{terms:?} {labels:?}")
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 1 } else { 256 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn a_program_keeps_every_term_and_every_node_apart(steps in vec(step(), 0..if cfg!(miri) { 12 } else { 80 })) {
        // Each run has seeds and starts of its own, and the numbers of the terms are the same.
        prop_assert_eq!(result_of(&steps), result_of(&steps));
    }
}
