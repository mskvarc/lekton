//! What a piece of work costs.

use crate::budget::{BYTES_PER_STEP, Budget, DEFAULT_STEPS, DEFAULT_STEPS_PER_MENTION, Limit, NUMBERS_PER_STEP, Unfinished};

/// The steps that `work` takes.
fn cost(work: impl FnOnce(&mut Budget) -> Result<(), Unfinished>) -> u64 {
    let mut budget = Budget::new(1_000);
    work(&mut budget).unwrap();
    1_000 - budget.left.unwrap()
}

#[test]
fn every_piece_of_work_takes_at_least_one_step() {
    for (count, steps) in [(0, 1), (BYTES_PER_STEP - 1, 1), (BYTES_PER_STEP, 2), (10 * BYTES_PER_STEP, 11)] {
        assert_eq!(cost(|budget| budget.spend_on_hash(count)), steps, "{count}");
    }
    for (count, steps) in [(0, 1), (NUMBERS_PER_STEP - 1, 1), (NUMBERS_PER_STEP, 2), (10 * NUMBERS_PER_STEP, 11)] {
        assert_eq!(cost(|budget| budget.spend_on_numbers(count)), steps, "{count}");
    }
}

#[test]
fn a_budget_can_be_spent_to_the_last_step_and_no_further() {
    let mut budget = Budget::new(3);
    assert_eq!(budget.spend(2), Ok(()));
    assert_eq!(budget.spend(1), Ok(()));
    assert_eq!(budget.exceeded(), None);
    assert_eq!(budget.spend(1), Err(Unfinished));
    assert_eq!(budget.exceeded(), Some(3));
    assert_eq!(budget.spend(0), Err(Unfinished));
}

#[test]
fn the_default_grows_with_the_uses_of_blank_nodes_and_a_fixed_one_does_not() {
    assert_eq!(Limit::Default.steps(0), DEFAULT_STEPS);
    assert_eq!(Limit::Default.steps(1_000), DEFAULT_STEPS + 1_000 * DEFAULT_STEPS_PER_MENTION);
    assert_eq!(Limit::Steps(7).steps(1_000), 7);
}
