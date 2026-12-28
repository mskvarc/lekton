//! Random operations on a dictionary, compared with a map that holds the terms as text.

use crate::{
    BlankScope,
    Dictionary,
    LanguageTag,
    Remap,
    TermId,
    TermRef,
    vocab::{rdf, xsd},
};
use alloc::{string::String, vec::Vec};
use proptest::{collection::vec, prelude::*};
use std::collections::{HashMap, HashSet};

/// A term as a caller writes it.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Term {
    /// An IRI.
    Iri(String),
    /// A literal with a lexical form and a datatype.
    Typed(String, String),
    /// A literal with a lexical form and a language tag.
    Tagged(String, String),
    /// The node of a label in one of two scopes.
    Labelled(usize, String),
    /// A node without a label, with a number that makes it different from every other.
    Fresh(usize),
}

/// The one built-in IRI among the terms, which every dictionary knows from the start.
const BUILT_IN: &str = "http://www.w3.org/2001/XMLSchema#integer";

/// A dictionary beside its model.
struct Checked {
    /// The dictionary under test.
    dictionary: Dictionary,
    /// The scopes of its labels.
    scopes: [BlankScope; 2],
    /// What every id stands for.
    model: HashMap<Term, TermId>,
}

impl Checked {
    /// An empty dictionary, whose model holds the built-in IRI.
    fn new() -> Checked {
        Checked {
            dictionary: Dictionary::new(),
            scopes: [BlankScope::new(), BlankScope::new()],
            model: HashMap::from([(Term::Iri(String::from(BUILT_IN)), xsd::INTEGER)]),
        }
    }

    /// Adds a term to both, and compares.
    fn add(&mut self, term: Term) -> anyhow::Result<()> {
        // Terms without a label are new each time.
        let term = if let Term::Fresh(_) = term { Term::Fresh(self.model.len()) } else { term };
        assert_eq!(self.get(&term)?, self.model.get(&term).copied());
        let id = match &term {
            Term::Iri(iri) => self.dictionary.iri(iri)?,
            Term::Typed(lexical, datatype) => {
                self.add(Term::Iri(datatype.clone()))?;
                let datatype = self.dictionary.iri(datatype)?;
                self.dictionary.literal(lexical, datatype)?
            }
            Term::Tagged(lexical, tag) => self.dictionary.lang_literal(lexical, LanguageTag::new(tag)?)?,
            Term::Labelled(scope, label) => self.dictionary.blank(&mut self.scopes[*scope], label)?,
            Term::Fresh(_) => self.dictionary.fresh_blank()?,
        };
        let known = *self.model.entry(term).or_insert(id);
        assert_eq!(known, id);
        Ok(())
    }

    /// The id of a term that was added before, which changes nothing.
    fn get(&self, term: &Term) -> anyhow::Result<Option<TermId>> {
        Ok(match term {
            Term::Iri(iri) => self.dictionary.get_iri(iri),
            Term::Typed(lexical, datatype) => self
                .dictionary
                .get_iri(datatype)
                .and_then(|datatype| self.dictionary.get_literal(lexical, datatype)),
            Term::Tagged(lexical, tag) => self.dictionary.get_lang_literal(lexical, LanguageTag::new(tag)?),
            Term::Labelled(scope, label) => self.scopes[*scope].get(label),
            Term::Fresh(_) => None,
        })
    }

    /// Checks that every id of the model reads back as its term, and that there are no other terms.
    fn check(&self) {
        let ids: HashMap<TermId, &Term> = self.model.iter().map(|(term, id)| (*id, term)).collect();
        assert_eq!(ids.len(), self.model.len());
        // The built-in IRI does not count.
        assert_eq!(self.dictionary.len(), self.model.len() - 1);
        for (term, id) in &self.model {
            check_text(&self.dictionary, *id, term);
            if let Term::Labelled(scope, label) = term {
                assert_eq!(self.scopes[*scope].label(*id), Some(label.as_str()));
                assert_eq!(self.scopes[1 - *scope].label(*id), None);
            }
        }
        for scope in &self.scopes {
            assert!(scope.iter().all(|(node, label)| scope.get(label) == Some(node)));
        }
    }
}

/// Checks what an id reads back as.
fn check_text(dictionary: &Dictionary, id: TermId, term: &Term) {
    match (dictionary.resolve(id).unwrap(), term) {
        (TermRef::Iri(iri), Term::Iri(expected)) => assert_eq!(iri, expected.as_str()),
        (TermRef::Blank(blank), Term::Labelled(..) | Term::Fresh(_)) => assert_eq!(blank.id(), id),
        (TermRef::Literal(literal), Term::Typed(lexical, datatype)) => {
            assert_eq!((literal.lexical(), literal.language()), (lexical.as_str(), None));
            assert_eq!(Some(literal.datatype()), dictionary.get_iri(datatype));
        }
        (TermRef::Literal(literal), Term::Tagged(lexical, tag)) => {
            assert_eq!((literal.lexical(), literal.datatype()), (lexical.as_str(), rdf::LANG_STRING));
            assert!(literal.language().is_some_and(|language| language == tag.as_str()));
        }
        (found, expected) => panic!("{found:?} was read back for {expected:?}"),
    }
}

/// Terms from a small set, so that many repeat.
fn term() -> impl Strategy<Value = Term> {
    let iri = prop_oneof!["http://e/[a-c]{0,2}", Just(String::from(BUILT_IN))];
    let lexical = "[ab\u{E9}\u{1F600}\"\\\\\n]{0,2}";
    prop_oneof![
        iri.clone().prop_map(Term::Iri),
        (lexical, iri).prop_map(|(lexical, datatype)| Term::Typed(lexical, datatype)),
        (lexical, "(de|en|x-[ab])").prop_map(|(lexical, tag)| Term::Tagged(lexical, tag)),
        (0..2_usize, "[ab][ab.]?[ab]").prop_map(|(scope, label)| Term::Labelled(scope, label)),
        Just(Term::Fresh(0)),
    ]
}

/// A dictionary with these terms, compared at every step.
fn filled(terms: Vec<Term>) -> anyhow::Result<Checked> {
    let mut checked = Checked::new();
    for term in terms {
        checked.add(term)?;
    }
    checked.check();
    Ok(checked)
}

/// Checks the new ids of the terms that moved from `from` to `to`, where `joined` says which blank nodes keep their label.
fn check_moved(from: &Checked, to: &Checked, ids: &Remap, joined: impl Fn(&Term) -> bool) {
    let new: HashSet<TermId> = from.model.values().filter_map(|old| ids.term(*old)).collect();
    assert_eq!(new.len(), from.model.len());
    let known: HashSet<TermId> = to.model.values().copied().collect();
    for (term, old) in &from.model {
        if old.is_blank() && !(joined(term) && to.model.contains_key(term)) {
            assert!(!known.contains(&ids.term(*old).unwrap()), "{term:?} was joined with another node");
        }
        let new = ids.term(*old).unwrap();
        check_text(&to.dictionary, new, term);
        let shares_an_id = !old.is_blank() || joined(term);
        assert_eq!(to.model.get(term) == Some(&new), shares_an_id && to.model.contains_key(term));
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 4 } else { 512 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn a_dictionary_gives_each_term_one_id(terms in vec(term(), 0..60)) {
        filled(terms).unwrap();
    }

    #[test]
    fn merging_adds_what_is_missing(here in vec(term(), 0..40), there in vec(term(), 0..40)) {
        let (mut here, there) = (filled(here).unwrap(), filled(there).unwrap());
        let missing = there.model.iter().filter(|(term, id)| id.is_blank() || !here.model.contains_key(term)).count();
        let count = here.dictionary.len();
        let ids = here.dictionary.merge(&there.dictionary).unwrap();
        prop_assert_eq!(here.dictionary.len(), count + missing);
        check_moved(&there, &here, &ids, |_| false);
    }

    #[test]
    fn joining_a_part_equals_reading_both_parts_in_turn(first in vec(term(), 0..40), second in vec(term(), 0..40)) {
        // One scope only, because a part has one.
        let one_scope = |terms: Vec<Term>| terms.into_iter().filter(|term| !matches!(term, Term::Labelled(1, _))).collect::<Vec<_>>();
        let (first, second) = (one_scope(first), one_scope(second));
        let whole = filled(first.iter().chain(&second).cloned().collect()).unwrap();
        let (mut joined, part) = (filled(first).unwrap(), filled(second).unwrap());
        let [scope, _] = &mut joined.scopes;
        let ids = joined.dictionary.merge_part(scope, &part.dictionary, &part.scopes[0]).unwrap();
        prop_assert_eq!(joined.dictionary.len(), whole.dictionary.len());
        prop_assert_eq!(joined.scopes[0].len(), whole.scopes[0].len());
        check_moved(&part, &joined, &ids, |term| matches!(term, Term::Labelled(..)));
        prop_assert!(part.scopes[0].iter().all(|(node, label)| joined.scopes[0].get(label) == ids.term(node)));
    }

    #[test]
    fn compacting_keeps_exactly_the_live_terms(terms in vec((term(), any::<bool>()), 0..60)) {
        let (terms, live): (Vec<_>, Vec<_>) = terms.into_iter().unzip();
        let checked = filled(terms.clone()).unwrap();
        let live: Vec<Term> = terms.into_iter().zip(live).filter(|(term, live)| *live && !matches!(term, Term::Fresh(_))).map(|(term, _)| term).collect();
        let (smaller, ids) = checked.dictionary.compact(live.iter().map(|term| checked.model[term])).unwrap();
        let expected = filled(live.clone()).unwrap();
        prop_assert_eq!(smaller.len(), expected.dictionary.len());
        for (term, old) in &checked.model {
            match ids.term(*old) {
                Some(new) => check_text(&smaller, new, term),
                None => prop_assert!(!live.contains(term)),
            }
        }
        let labels = ids.blank_scope(&checked.scopes[0]).unwrap();
        prop_assert!(labels.iter().all(|(node, label)| labels.label(node) == Some(label) && smaller.resolve(node).is_some()));
        prop_assert_eq!(labels.len(), expected.scopes[0].len());
    }
}
