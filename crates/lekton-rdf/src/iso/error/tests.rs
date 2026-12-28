//! What a comparison without an answer is reported as.

use crate::iso::{
    IsoError,
    IsoErrorKind,
    budget::{Budget, Limit},
    incidence::Incidence,
};
use alloc::string::ToString;

#[test]
fn a_budget_that_ran_out_is_told_apart_from_a_size_and_from_a_defect() {
    let mut budget = Budget::new(Limit::Steps(5), 0);
    budget.spend(5).unwrap();
    for (use_count, kind, text) in [
        (
            Incidence::MOST_USES,
            IsoErrorKind::Internal,
            "the comparison broke off because of a defect in the library, which no budget makes up for",
        ),
        (
            Incidence::MOST_USES + 1,
            IsoErrorKind::Capacity,
            "a dataset has blank nodes at more than 2147483647 positions of its quads, which is the most that a comparison can count",
        ),
    ] {
        let error = IsoError::unfinished(&budget, use_count);
        assert_eq!((error.kind(), error.budget(), error.term()), (kind, None, None));
        assert_eq!(error.to_string(), text);
    }

    budget.spend(1).unwrap_err();
    for use_count in [0, Incidence::MOST_USES + 1] {
        let error = IsoError::unfinished(&budget, use_count);
        assert_eq!((error.kind(), error.budget()), (IsoErrorKind::BudgetExceeded, Some(5)));
    }
}
