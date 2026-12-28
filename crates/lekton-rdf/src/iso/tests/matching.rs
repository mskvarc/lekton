//! Finding partners for the components of a group, where the verdicts come from a list.

use crate::iso::{
    budget::{Budget, Limit},
    components::{Group, Span},
    matching::{Matching, Task, Verdict},
    sides::Sides,
};
use alloc::{vec, vec::Vec};
use proptest::{collection::vec, option, prelude::*};

/// The number of nodes of each component.
const SIZE: u32 = 2;

/// The verdict on components that are isomorphic if they have the same letter, with the number of comparisons and the
/// partner of each component.
fn match_letters(first: &[u8], second: &[u8]) -> (Verdict, usize, Vec<u32>) {
    let length = u32::try_from(first.len()).unwrap() * SIZE;
    let starts = Sides { first: 0, second: 0 };
    let mut matching = Matching::new(Group::new(Span { starts, length }, SIZE), &mut Budget::new(Limit::None, 0)).unwrap();
    let mut partners = vec![u32::MAX; first.len()];
    let mut comparisons = 0;
    loop {
        match matching.task() {
            Task::Compare(span) => {
                comparisons += 1;
                let (one, other) = (span.starts.first / SIZE, span.starts.second / SIZE);
                if first[one as usize] == second[other as usize] {
                    partners[one as usize] = other;
                    matching.record(Verdict::Same);
                } else {
                    matching.record(Verdict::Different);
                }
            }
            Task::Finished(verdict) => return (verdict, comparisons, partners),
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(miri) { 4 } else { 512 }, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn components_get_partners_exactly_when_both_graphs_have_equally_many_of_each_kind(
        (first, second) in vec(0..4_u8, 1..20).prop_flat_map(|letters| (Just(letters.clone()), Just(letters).prop_shuffle())),
        changed in option::of((0..20_usize, 0..4_u8)),
    ) {
        let mut second = second;
        if let Some((place, letter)) = changed {
            let place = place % second.len();
            second[place] = letter;
        }
        let sorted = |letters: &[u8]| {
            let mut letters = letters.to_vec();
            letters.sort_unstable();
            letters
        };
        let (verdict, comparisons, partners) = match_letters(&first, &second);
        assert_eq!(verdict == Verdict::Same, sorted(&first) == sorted(&second));
        // Each component is compared at most once with each one that is left.
        assert!(comparisons <= first.len() * (first.len() + 1) / 2);
        if verdict == Verdict::Same {
            let mut seen = partners.clone();
            seen.sort_unstable();
            assert!(seen.into_iter().eq(0..u32::try_from(first.len()).unwrap()));
            for (letter, partner) in first.iter().zip(partners) {
                assert_eq!(*letter, second[partner as usize]);
            }
        }
    }
}

#[test]
fn equal_components_in_the_same_order_are_compared_once() {
    assert_eq!(match_letters(&[1; 100], &[1; 100]), (Verdict::Same, 100, (0..100).collect()));
}

#[test]
fn two_kinds_in_opposite_orders_take_a_few_comparisons_for_each_component() {
    let count = if cfg!(miri) { 20 } else { 1000 };
    let first: Vec<u8> = (0..2 * count).map(|number| u8::from(number < count)).collect();
    let second: Vec<u8> = first.iter().rev().copied().collect();
    let (verdict, comparisons, _) = match_letters(&first, &second);
    assert_eq!(verdict, Verdict::Same);
    assert!(comparisons <= 3 * count, "{comparisons}");
}
