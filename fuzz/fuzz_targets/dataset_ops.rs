//! Compares a series of changes and queries on a dataset with a plain set of quads, for every choice of orders.
#![no_main]

use lekton_rdf::{Dataset, Dictionary, GraphName, GraphSlot, GraphView, Indexes, Pattern, Quad, Slot, TermId, Triple, vocab};
use libfuzzer_sys::fuzz_target;
use std::collections::BTreeSet;

/// The terms that quads and patterns are made of. They are few, so that many quads share some of them.
struct Terms {
    /// Terms for a subject or a graph name.
    nodes: Vec<TermId>,
    /// Terms for a predicate.
    predicates: Vec<TermId>,
    /// Terms for an object.
    objects: Vec<TermId>,
}

impl Terms {
    /// Terms of one dictionary, some of which can stand in every position.
    fn new() -> Terms {
        let mut dictionary = Dictionary::new();
        let blanks: Vec<TermId> = (0..4).filter_map(|_| dictionary.fresh_blank().ok()).collect();
        let iris: Vec<TermId> = (0..4)
            .filter_map(|number| dictionary.iri(&format!("http://example.com/{number}")).ok())
            .collect();
        let literals = (0..8).filter_map(|number| dictionary.literal(&format!("{number}"), vocab::xsd::INTEGER).ok());
        let nodes: Vec<TermId> = blanks.into_iter().chain(iris.iter().copied()).collect();
        Terms {
            objects: nodes.iter().copied().chain(literals).collect(),
            nodes,
            predicates: iris,
        }
    }

    /// The quad that three bytes name. Every byte names a term, and about half of them the default graph.
    fn quad(&self, bytes: &mut impl Iterator<Item = u8>) -> Option<Quad> {
        let (first, second, graph) = (bytes.next()?, bytes.next()?, bytes.next()?);
        let subject = pick(&self.nodes, first % 16)?;
        let predicate = pick(&self.predicates, first / 16)?;
        let triple = Triple::new(subject, predicate, pick(&self.objects, second)?).ok()?;
        if graph % 2 == 0 {
            Some(triple.into())
        } else {
            triple.in_graph(pick(&self.nodes, graph / 2)?).ok()
        }
    }

    /// The pattern that four bytes name.
    fn pattern(&self, bytes: &mut impl Iterator<Item = u8>) -> Option<Pattern> {
        let pattern = Pattern::ANY
            .subject(slot(&self.nodes, bytes.next()?)?)
            .predicate(slot(&self.predicates, bytes.next()?)?)
            .object(slot(&self.objects, bytes.next()?)?);
        let graph = bytes.next()?;
        Some(pattern.graph(match graph % 8 {
            0 | 1 => GraphSlot::Any,
            2 => GraphSlot::Default,
            3 => GraphSlot::AnyNamed,
            4 => GraphSlot::Var(graph / 8 % 3),
            _ => GraphSlot::Is(pick(&self.nodes, graph / 8)?),
        }))
    }
}

/// One of the terms.
fn pick(terms: &[TermId], number: u8) -> Option<TermId> {
    terms.get(usize::from(number).checked_rem(terms.len())?).copied()
}

/// What a byte asks of a position that holds one of the terms.
fn slot(terms: &[TermId], byte: u8) -> Option<Slot> {
    Some(match byte % 4 {
        0 | 1 => Slot::Any,
        2 => Slot::Var(byte / 4 % 3),
        _ => Slot::Is(pick(terms, byte / 4)?),
    })
}

/// The orders whose bits are set, or the default ones if none is.
fn indexes(bits: u8) -> Indexes {
    let orders = [Indexes::SPOG, Indexes::POSG, Indexes::OSPG, Indexes::GSPO, Indexes::GPOS, Indexes::GOSP];
    let chosen = orders.into_iter().enumerate().filter(|(bit, _)| bits & (1 << bit) != 0);
    chosen.map(|(_, order)| order).reduce(Indexes::union).unwrap_or_default()
}

/// Checks that a query gives these items, each once.
fn check<T: Ord>(found: impl Iterator<Item = T>, expected: impl Iterator<Item = T>) {
    let mut found: Vec<T> = found.collect();
    found.sort_unstable();
    let expected: BTreeSet<T> = expected.collect();
    assert!(found.iter().eq(expected.iter()), "a query gave other items than the plain set");
}

/// Compares every query for a pattern.
fn check_queries(dataset: &Dataset, model: &BTreeSet<Quad>, pattern: Pattern) {
    let matching = || model.iter().copied().filter(|quad| pattern.matches(*quad));
    check(dataset.scan(pattern), matching());
    check(dataset.subjects(pattern), matching().map(Quad::subject));
    check(dataset.predicates(pattern), matching().map(Quad::predicate));
    check(dataset.objects(pattern), matching().map(Quad::object));
    let names: BTreeSet<GraphName> = model.iter().map(|quad| quad.graph()).chain([GraphName::Default]).collect();
    check(dataset.graphs().map(GraphView::name), names.into_iter());
    for graph in dataset.graphs() {
        check(graph.scan(pattern), matching().filter(|quad| quad.graph() == graph.name()));
    }
}

/// Makes the change or the query that the next bytes name on both. `None` is the end of the input.
fn step(terms: &Terms, dataset: &mut Dataset, model: &mut BTreeSet<Quad>, bytes: &mut impl Iterator<Item = u8>) -> Option<()> {
    let operation = bytes.next()?;
    match operation % 8 {
        0 | 1 => {
            let quad = terms.quad(bytes)?;
            assert_eq!(dataset.insert(quad), model.insert(quad));
        }
        2 | 3 => {
            let quads: Vec<Quad> = (0..operation / 8).map_while(|_| terms.quad(bytes)).collect();
            dataset.extend(quads.iter().copied());
            model.extend(quads);
        }
        4 => {
            let quad = terms.quad(bytes)?;
            assert_eq!(dataset.remove(quad), model.remove(&quad));
        }
        5 => {
            let pattern = terms.pattern(bytes)?;
            let before = model.len();
            model.retain(|quad| !pattern.matches(*quad));
            assert_eq!(dataset.remove_matching(pattern), before - model.len());
        }
        _ => check_queries(dataset, model, terms.pattern(bytes)?),
    }
    Some(())
}

fuzz_target!(|input: &[u8]| {
    let terms = Terms::new();
    let mut bytes = input.iter().copied();
    let mut dataset = Dataset::with_indexes(indexes(bytes.next().unwrap_or_default()));
    let mut model = BTreeSet::new();
    while step(&terms, &mut dataset, &mut model, &mut bytes).is_some() {
        assert_eq!(dataset.len(), model.len());
    }
    // A pattern for each position, so that every order that is kept is compared as a whole at the end.
    check(dataset.iter(), model.iter().copied());
    for quad in model.iter().take(4).copied() {
        assert!(dataset.contains(quad));
        for pattern in [
            Pattern::ANY.subject(quad.subject()),
            Pattern::ANY.predicate(quad.predicate()),
            Pattern::ANY.object(quad.object()),
        ] {
            check_queries(&dataset, &model, pattern);
            check_queries(&dataset, &model, pattern.graph(quad.graph()));
        }
    }
});
