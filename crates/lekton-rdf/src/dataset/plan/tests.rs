//! Tests of the choice of the orders and of the rows that are read.

use crate::{
    GraphName,
    GraphSlot,
    Indexes,
    Pattern,
    Position,
    Quad,
    Slot,
    dataset::{order::Order, plan::Plan, row::Row},
    vocab::rdf,
};
use alloc::vec::Vec;

/// A pattern that fixes the positions whose bit is set, the subject having the lowest.
fn fixing(mask: u8) -> Pattern {
    let slot = |bit: u8| if mask & (1 << bit) == 0 { Slot::Any } else { Slot::Is(rdf::NIL) };
    let graph = if mask & 8 == 0 { GraphSlot::Any } else { GraphSlot::Is(rdf::NIL) };
    Pattern::ANY.subject(slot(0)).predicate(slot(1)).object(slot(2)).graph(graph)
}

/// The orders by name.
const NAMES: [(Order, Indexes, &str); 6] = [
    (Order::Spog, Indexes::SPOG, "SPOG"),
    (Order::Posg, Indexes::POSG, "POSG"),
    (Order::Ospg, Indexes::OSPG, "OSPG"),
    (Order::Gspo, Indexes::GSPO, "GSPO"),
    (Order::Gpos, Indexes::GPOS, "GPOS"),
    (Order::Gosp, Indexes::GOSP, "GOSP"),
];

/// The part of the mask that the start of an order covers.
fn covered(order: Order, mask: u8) -> u8 {
    let (_, _, name) = NAMES.into_iter().find(|(other, _, _)| *other == order).unwrap();
    let bits = name.chars().map(|letter| 1 << "SPOG".find(letter).unwrap());
    bits.take_while(|bit| mask & bit != 0).sum()
}

#[test]
fn every_order_that_can_be_the_best_is_in_the_plan() {
    // Under Miri a few sets of orders do.
    for set in (1..64_u32).step_by(if cfg!(miri) { 21 } else { 1 }) {
        let kept: Vec<_> = NAMES
            .into_iter()
            .enumerate()
            .filter(|(bit, _)| set & (1 << bit) != 0)
            .map(|(_, names)| names)
            .collect();
        let indexes = kept.iter().map(|(_, indexes, _)| *indexes).reduce(Indexes::union).unwrap();
        for mask in 0..16_u8 {
            let plan = Plan::new(indexes, fixing(mask), None);
            let read: Vec<u8> = [Some(plan.first), plan.other]
                .into_iter()
                .flatten()
                .map(|stretch| {
                    assert!(stretch.order.is_in(indexes));
                    covered(stretch.order, mask)
                })
                .collect();
            for (order, _, _) in &kept {
                let positions = covered(*order, mask);
                assert!(read.iter().any(|read| read & positions == positions), "{indexes:?} {mask:04b} {order:?}");
            }
            // Neither of two is there for nothing.
            if let [first, other] = read[..] {
                assert!(first & other != first && first & other != other, "{indexes:?} {mask:04b}");
            }
            // The rows alone decide if every fixed position is in front.
            assert_eq!(plan.filter.is_none(), read[0] == mask, "{indexes:?} {mask:04b}");
        }
    }
}

#[test]
fn every_order_together_serves_every_pattern_without_a_filter() {
    // Subject and object are together in front of OSPG, and the graph is in front of the other three.
    for mask in 0..16_u8 {
        let plan = Plan::new(Indexes::ALL, fixing(mask), None);
        assert_eq!((plan.filter, plan.other), (None, None), "{mask:04b}");
    }
}

#[test]
fn an_earlier_order_is_read_where_two_serve_equally_well() {
    let graph = Pattern::ANY.graph(rdf::NIL);
    for (indexes, pattern, order) in [
        (Indexes::ALL, Pattern::ANY, Order::Spog),
        (Indexes::POSG | Indexes::OSPG | Indexes::GSPO, Pattern::ANY, Order::Posg),
        (Indexes::GPOS | Indexes::GOSP, Pattern::ANY, Order::Gpos),
        (Indexes::ALL, graph, Order::Gspo),
        (Indexes::GOSP | Indexes::GPOS | Indexes::SPOG, graph, Order::Gpos),
        (Indexes::ALL, fixing(15), Order::Spog),
        // One fixed position is in front of either order.
        (Indexes::default(), graph.predicate(rdf::TYPE), Order::Posg),
    ] {
        assert_eq!(Plan::new(indexes, pattern, None).first.order, order, "{indexes:?} {pattern:?}");
    }
}

#[test]
fn an_order_that_groups_the_wanted_position_is_preferred() {
    let graph = Pattern::ANY.graph(rdf::NIL);
    for (position, order) in [
        (Position::Subject, Order::Gspo),
        (Position::Predicate, Order::Gpos),
        (Position::Object, Order::Gosp),
    ] {
        let plan = Plan::new(Indexes::ALL, graph, Some(position));
        assert_eq!((plan.first.order, plan.first.group_depth, plan.other), (order, Some(2), None));
    }
    // A longer fixed start is worth more.
    let plan = Plan::new(Indexes::ALL, Pattern::ANY.predicate(rdf::TYPE), Some(Position::Subject));
    assert_eq!((plan.first.order, plan.first.group_depth, plan.other), (Order::Posg, None, None));
    // An order that groups is read first even if the other one leaves fewer rows, which are then the way out.
    for (pattern, position, first, other) in [
        (graph, Position::Predicate, Order::Posg, Order::Gspo),
        (graph, Position::Object, Order::Ospg, Order::Gspo),
        (graph.predicate(rdf::TYPE), Position::Subject, Order::Gspo, Order::Posg),
        (graph.predicate(rdf::TYPE), Position::Object, Order::Posg, Order::Gspo),
    ] {
        let plan = Plan::new(Indexes::default(), pattern, Some(position));
        assert_eq!(
            (plan.first.order, plan.other.map(|other| other.order)),
            (first, Some(other)),
            "{pattern:?} {position:?}"
        );
        assert!(plan.first.group_depth.is_some());
    }
    // The names of the graphs are asked for without the default graph.
    let plan = Plan::new(Indexes::default(), Pattern::ANY.graph(GraphSlot::AnyNamed), Some(Position::Graph));
    assert_eq!((plan.first.order, plan.first.group_depth, plan.other), (Order::Gspo, Some(1), None));
}

#[test]
fn a_search_for_named_graphs_starts_behind_the_default_graph() {
    let row = |graph| Row::new(Order::Gspo, Quad::new(rdf::NIL, rdf::TYPE, rdf::LIST, graph).unwrap());
    let named = Pattern::ANY.graph(GraphSlot::AnyNamed);
    let shared = Pattern::ANY.object(Slot::Var(0)).graph(GraphSlot::Var(0));
    for indexes in [Indexes::GSPO, Indexes::default(), Indexes::ALL] {
        for (pattern, filter) in [(named, None), (shared, Some(shared))] {
            let plan = Plan::new(indexes, pattern, None);
            assert_eq!((plan.first.order, plan.other, plan.filter), (Order::Gspo, None, filter));
            let rows = plan.first.low..=plan.first.high;
            assert!(!rows.contains(&row(GraphName::Default)) && rows.contains(&row(GraphName::Named(rdf::NIL))));
        }
    }
    // The graph comes last here, but everything in front of it is fixed.
    let plan = Plan::new(Indexes::SPOG, fixing(7).graph(GraphSlot::AnyNamed), None);
    assert_eq!(plan.filter, None);
    assert!(Plan::new(Indexes::SPOG, named, None).filter.is_some());
    let plan = Plan::new(Indexes::default(), fixing(7).graph(GraphSlot::AnyNamed), None);
    assert_eq!((plan.first.order, plan.other), (Order::Spog, None));
}

#[test]
fn a_variable_is_checked_only_if_it_repeats() {
    let alone = Pattern::ANY.subject(Slot::Var(0)).object(Slot::Var(1)).graph(GraphSlot::Var(2));
    assert_eq!(Plan::new(Indexes::ALL, alone, None).filter, None);
    let repeated = alone.predicate(Slot::Var(1));
    assert_eq!(Plan::new(Indexes::ALL, repeated, None).filter, Some(repeated));
}
