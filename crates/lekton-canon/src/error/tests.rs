//! What a canonicalization without a result is reported as.

use crate::{CanonError, CanonErrorKind, budget::Budget};
use alloc::string::ToString;

#[test]
fn a_budget_that_ran_out_is_told_apart_from_a_defect() {
    let mut budget = Budget::new(5);
    budget.spend(5).unwrap();
    let defect = CanonError::unfinished(&budget);
    assert_eq!((defect.kind(), defect.budget(), defect.term()), (CanonErrorKind::Internal, None, None));
    assert_eq!(
        defect.to_string(),
        "the canonicalization broke off because of a defect in the library, which no budget makes up for"
    );

    budget.spend(1).unwrap_err();
    let exceeded = CanonError::unfinished(&budget);
    assert_eq!((exceeded.kind(), exceeded.budget()), (CanonErrorKind::BudgetExceeded, Some(5)));
}
