//! Collecting the statements of each blank node.

use crate::canonicalization::mentions::{Mentions, Node};
use alloc::vec::Vec;

#[test]
fn a_statement_counts_once_for_each_node_in_it() {
    let text = "_:a <x:p> _:a _:a .\n_:a <x:p> _:b _:c .\n<x:s> <x:p> _:b .\n<x:s> <x:p> <x:o> .\n";
    let document = lekton_nquads::parse(text).unwrap();
    let mentions = Mentions::new(document.dataset());
    let counts: Vec<usize> = Node::all().map_while(|node| mentions.of(node).ok()).map(<[_]>::len).collect();
    assert_eq!(counts, [2, 2, 1]);
    assert_eq!((mentions.blanks().len(), mentions.len()), (3, 5));
}
