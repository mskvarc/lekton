//! The order in which permutations are tried.

use crate::canonicalization::n_degree::permutation::next_permutation;
use alloc::{collections::BTreeSet, vec::Vec};

#[test]
fn every_order_comes_once() {
    for length in 0..7_usize {
        let mut items: Vec<usize> = (0..length).collect();
        let mut seen = BTreeSet::from([items.clone()]);
        while next_permutation(&mut items) {
            assert!(seen.insert(items.clone()), "{items:?} came twice");
        }
        assert_eq!(seen.len(), (1..=length).product::<usize>().max(1));
    }
}

#[test]
fn equal_items_are_not_swapped() {
    let mut items = [1, 1, 2, 2];
    let mut count = 1;
    while next_permutation(&mut items) {
        count += 1;
    }
    assert_eq!(count, 6);
}
