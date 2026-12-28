//! Tests of the orders.

use crate::{Indexes, Position, dataset::order::Order};
use alloc::vec::Vec;

#[test]
fn restoring_undoes_arranging() {
    for order in Order::ALL {
        assert_eq!(order.restore(order.arrange([1, 2, 3, 4])), [1, 2, 3, 4], "{order:?}");
    }
}

#[test]
fn an_order_is_named_after_its_positions() {
    let letters = |order: Order| {
        order.positions().map(|position| match position {
            Position::Subject => 'S',
            Position::Predicate => 'P',
            Position::Object => 'O',
            Position::Graph => 'G',
        })
    };
    let expected = [
        (Indexes::SPOG, "SPOG"),
        (Indexes::POSG, "POSG"),
        (Indexes::OSPG, "OSPG"),
        (Indexes::GSPO, "GSPO"),
        (Indexes::GPOS, "GPOS"),
        (Indexes::GOSP, "GOSP"),
    ];
    for (indexes, name) in expected {
        let kept: Vec<Order> = Order::ALL.into_iter().filter(|order| order.is_in(indexes)).collect();
        assert_eq!(kept.len(), 1);
        assert!(name.chars().eq(letters(kept[0])), "{name}");
    }
}
