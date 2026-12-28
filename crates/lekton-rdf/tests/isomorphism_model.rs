//! Isomorphism of small random datasets, compared with trying every mapping.

use lekton_rdf::{Document, GraphName, Quad, TermId, iso, vocab::rdf};
use proptest::{bool::weighted, collection::vec, prelude::*, sample::subsequence};
use std::collections::BTreeSet;

/// The number of blank nodes a dataset can use.
const NODES: usize = 6;

/// A term of a statement, where a number below [`NODES`] is a blank node and a higher one an IRI.
type Name = usize;

/// The names of the subject, the object and the graph of a statement, with one of two predicates.
type Statement = (Name, bool, Name, Option<Name>);

/// Replaces the blank nodes of a statement.
fn rename((subject, predicate, object, graph): Statement, names: &[Name]) -> Statement {
    let of = |name: Name| names.get(name).copied().unwrap_or(name);
    (of(subject), predicate, of(object), graph.map(of))
}

/// A statement, mostly between blank nodes and mostly in the default graph, so that datasets are often alike.
fn statement() -> impl Strategy<Value = Statement> {
    let name = || prop_oneof![12 => 0..NODES, 1 => Just(NODES)];
    let graph = prop_oneof![6 => Just(None), 1 => (0..=NODES).prop_map(Some)];
    (name(), weighted(0.2), name(), graph)
}

/// Every order of the blank nodes.
fn permutations() -> Vec<Vec<Name>> {
    let mut found = vec![vec![]];
    for node in 0..NODES {
        found = found
            .into_iter()
            .flat_map(|shorter: Vec<Name>| {
                (0..=shorter.len()).map(move |place| {
                    let mut longer = shorter.clone();
                    longer.insert(place, node);
                    longer
                })
            })
            .collect();
    }
    found
}

/// Whether some renaming of the blank nodes turns one set into the other.
fn is_isomorphic(first: &BTreeSet<Statement>, second: &BTreeSet<Statement>) -> bool {
    // A renaming keeps different statements apart, so equally many that are all found are all there are.
    let turns_into = |names: &Vec<Name>| first.iter().all(|statement| second.contains(&rename(*statement, names)));
    first.len() == second.len() && permutations().iter().any(turns_into)
}

/// The document of some statements, whose terms are added in the order of the statements.
fn document(statements: &[Statement]) -> anyhow::Result<Document> {
    let mut document = Document::new();
    for (subject, predicate, object, graph) in statements {
        let mut term = |name: Name| match name {
            NODES => document.iri("http://example.com/iri"),
            blank => document.blank(&format!("n{blank}")),
        };
        let (subject, object) = (term(*subject)?, term(*object)?);
        let graph = match graph {
            Some(name) => GraphName::Named(term(*name)?),
            None => GraphName::Default,
        };
        let predicate = if *predicate { rdf::FIRST } else { rdf::REST };
        document.insert(Quad::new(subject, predicate, object, graph)?)?;
    }
    Ok(document)
}

/// Compares the answer for two datasets with the one of the plain definition, in both directions.
fn check(first: &[Statement], second: &[Statement]) -> anyhow::Result<bool> {
    let expected = is_isomorphic(&first.iter().copied().collect(), &second.iter().copied().collect());
    let (first, second) = (document(first)?, document(second)?);
    for (from, to) in [(&first, &second), (&second, &first)] {
        assert_eq!(iso::isomorphic(from, to)?, expected);
        let bijection = iso::bijection(from, to)?;
        assert_eq!(bijection.is_some(), expected);
        let Some(bijection) = bijection else { continue };
        let blanks = |document: &Document| -> BTreeSet<TermId> { document.dataset().iter().flat_map(Quad::terms).filter(|term| term.is_blank()).collect() };
        assert_eq!(bijection.iter().map(|(blank, _)| blank).collect::<BTreeSet<_>>(), blanks(from));
        assert_eq!(bijection.iter().map(|(_, partner)| partner).collect::<BTreeSet<_>>(), blanks(to));
        assert_eq!(bijection.len(), blanks(from).len());
        // Written with the labels of the partners, one document is the other.
        let lines = |document: &Document, partner: &dyn Fn(TermId) -> Option<TermId>| -> BTreeSet<String> {
            let line = |quad: Quad| {
                quad.display_with(document.dictionary(), |blank| {
                    partner(blank).and_then(|partner| to.blank_scope().label(partner))
                })
                .to_string()
            };
            document.dataset().iter().map(line).collect()
        };
        assert_eq!(lines(from, &|blank| bijection.get(blank)), lines(to, &Some));
    }
    Ok(expected)
}

/// Statements that give every node one link of each shuffled list, so that no node differs from another in its number of
/// links.
fn links(shuffles: &[Vec<Name>]) -> Vec<Statement> {
    let of_one = |targets: &Vec<Name>| {
        targets
            .iter()
            .enumerate()
            .map(|(subject, object)| (subject, false, *object, None))
            .collect::<Vec<_>>()
    };
    shuffles.iter().flat_map(of_one).collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn unrelated_datasets_get_the_answer_of_the_definition(first in vec(statement(), 1..5), second in vec(statement(), 1..5)) {
        check(&first, &second).unwrap();
    }

    #[test]
    fn a_renamed_dataset_is_isomorphic(
        statements in vec(statement(), 0..14),
        names in Just((0..NODES).collect::<Vec<Name>>()).prop_shuffle(),
        turn in 0..14_usize,
    ) {
        let mut renamed: Vec<Statement> = statements.iter().map(|statement| rename(*statement, &names)).collect();
        let count = renamed.len();
        renamed.rotate_left(turn.checked_rem(count).unwrap_or(0));
        assert!(check(&statements, &renamed).unwrap());
    }

    #[test]
    fn a_changed_dataset_gets_the_answer_of_the_definition(
        statements in vec(statement(), 1..14),
        names in Just((0..NODES).collect::<Vec<Name>>()).prop_shuffle(),
        changed in 0..14_usize,
        other in statement(),
    ) {
        let mut renamed: Vec<Statement> = statements.iter().map(|statement| rename(*statement, &names)).collect();
        let place = changed % renamed.len();
        renamed[place] = other;
        check(&statements, &renamed).unwrap();
    }

    #[test]
    fn a_dataset_with_two_objects_exchanged_gets_the_answer_of_the_definition(
        statements in vec(statement(), 2..14),
        names in Just((0..NODES).collect::<Vec<Name>>()).prop_shuffle(),
        places in subsequence((0..14_usize).collect::<Vec<_>>(), 2),
    ) {
        // Every node keeps its number of statements, which leaves the difference to the search.
        let mut renamed: Vec<Statement> = statements.iter().map(|statement| rename(*statement, &names)).collect();
        let (one, two) = (places[0] % renamed.len(), places[1] % renamed.len());
        (renamed[one].2, renamed[two].2) = (renamed[two].2, renamed[one].2);
        check(&statements, &renamed).unwrap();
    }
    #[test]
    fn datasets_of_evenly_linked_nodes_get_the_answer_of_the_definition(
        first in vec(Just((0..NODES).collect::<Vec<Name>>()).prop_shuffle(), 2),
        second in vec(Just((0..NODES).collect::<Vec<Name>>()).prop_shuffle(), 2),
        count in 1..3_usize,
    ) {
        check(&links(&first[..count]), &links(&second[..count])).unwrap();
    }
}
