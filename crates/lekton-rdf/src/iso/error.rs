//! Comparisons that end without an answer.

use crate::{
    TermId,
    iso::{budget::Budget, incidence::Incidence, sides::Side},
};
use core::{error::Error, fmt};

/// Two datasets could not be compared.
///
/// It never means that the datasets differ, which is an answer and not an error. For an unknown term the message says which
/// of the two datasets holds it.
///
/// ```
/// use lekton_rdf::{Document, iso, iso::IsoErrorKind, vocab};
///
/// let mut document = Document::new();
/// let node = document.fresh_blank()?;
/// document.add(node, vocab::rdf::REST, vocab::rdf::NIL)?;
///
/// let stopped = iso::Options::new()
///     .budget(0)
///     .isomorphic(&document, &document)
///     .err();
/// assert_eq!(
///     stopped.map(|error| error.kind()),
///     Some(IsoErrorKind::BudgetExceeded)
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IsoError {
    /// What stopped the comparison.
    obstacle: Obstacle,
}

/// What stopped a comparison, with everything that belongs to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Obstacle {
    /// The budget of so many steps ran out.
    Budget(u64),
    /// A dataset uses blank nodes more often than a comparison can count.
    Capacity,
    /// This crate has a defect.
    Internal,
    /// One of the datasets holds this id, and its dictionary does not.
    Unknown(Side, TermId),
}

impl IsoError {
    /// The error of a comparison that ended without an answer. It had this budget, and one of the datasets uses blank nodes
    /// `use_count` times and the other one no more often.
    pub(super) const fn unfinished(budget: &Budget, use_count: usize) -> IsoError {
        let obstacle = match budget.exceeded() {
            Some(steps) => Obstacle::Budget(steps),
            None if use_count > Incidence::MOST_USES => Obstacle::Capacity,
            None => Obstacle::Internal,
        };
        IsoError { obstacle }
    }

    /// The error of a dataset with an id that its dictionary does not have.
    pub(super) const fn unknown_term(side: Side, term: TermId) -> IsoError {
        IsoError {
            obstacle: Obstacle::Unknown(side, term),
        }
    }

    /// What stopped the comparison.
    ///
    /// ```
    /// use lekton_rdf::iso::{IsoError, IsoErrorKind};
    ///
    /// fn worth_a_larger_budget(error: &IsoError) -> bool {
    ///     error.kind() == IsoErrorKind::BudgetExceeded
    /// }
    /// ```
    #[must_use]
    pub const fn kind(&self) -> IsoErrorKind {
        match self.obstacle {
            Obstacle::Budget(_) => IsoErrorKind::BudgetExceeded,
            Obstacle::Capacity => IsoErrorKind::Capacity,
            Obstacle::Internal => IsoErrorKind::Internal,
            Obstacle::Unknown(..) => IsoErrorKind::UnknownTerm,
        }
    }

    /// The number of steps of the budget that ran out, or `None` for an error of another kind than
    /// [`BudgetExceeded`](IsoErrorKind::BudgetExceeded). It is the budget of the caller, or the default one for datasets of this
    /// size.
    ///
    /// ```
    /// use lekton_rdf::{Document, iso, iso::IsoError};
    ///
    /// /// Compares two documents, with ten times the default budget if that runs out.
    /// fn compare(first: &Document, second: &Document) -> Result<bool, IsoError> {
    ///     let answer = iso::isomorphic(first, second);
    ///     match answer.as_ref().err().and_then(IsoError::budget) {
    ///         Some(steps) => iso::Options::new()
    ///             .budget(steps.saturating_mul(10))
    ///             .isomorphic(first, second),
    ///         None => answer,
    ///     }
    /// }
    ///
    /// assert!(compare(&Document::new(), &Document::new())?);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn budget(&self) -> Option<u64> {
        match self.obstacle {
            Obstacle::Budget(steps) => Some(steps),
            Obstacle::Capacity | Obstacle::Internal | Obstacle::Unknown(..) => None,
        }
    }

    /// The id that is not in the dictionary of its dataset, or `None` for an error of another kind than
    /// [`UnknownTerm`](IsoErrorKind::UnknownTerm).
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Document, Triple, iso, vocab};
    ///
    /// let mut document = Document::new();
    /// let alice = document.iri("http://example.com/alice")?;
    /// let dataset = Dataset::from_iter([Triple::new(alice, vocab::rdf::TYPE, vocab::rdf::LIST)?]);
    ///
    /// let wrong_dictionary = Dictionary::new();
    /// let refused = iso::isomorphic(dataset.view(&wrong_dictionary), &document).err();
    /// assert_eq!(refused.and_then(|error| error.term()), Some(alice));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn term(&self) -> Option<TermId> {
        match self.obstacle {
            Obstacle::Budget(_) | Obstacle::Capacity | Obstacle::Internal => None,
            Obstacle::Unknown(_, term) => Some(term),
        }
    }
}

impl fmt::Display for IsoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.obstacle {
            Obstacle::Budget(steps) => write!(
                f,
                "the budget of {steps} steps ran out before it was certain whether the datasets are isomorphic"
            ),
            Obstacle::Capacity => write!(
                f,
                "a dataset has blank nodes at more than {} positions of its quads, which is the most that a comparison can count",
                Incidence::MOST_USES
            ),
            Obstacle::Internal => f.write_str("the comparison broke off because of a defect in the library, which no budget makes up for"),
            Obstacle::Unknown(side, term) => {
                let dataset = match side {
                    Side::First => "first",
                    Side::Second => "second",
                };
                write!(f, "{} of the {dataset} dataset is not in its dictionary", term.kind().with_article())
            }
        }
    }
}

impl Error for IsoError {}

/// Why two datasets could not be compared.
///
/// The enum is non-exhaustive, because a later release can tell more cases apart. An error that has one of these kinds today can
/// then get a new one.
///
/// ```
/// use lekton_rdf::iso::IsoErrorKind;
///
/// fn advice(kind: IsoErrorKind) -> &'static str {
///     match kind {
///         IsoErrorKind::BudgetExceeded => "raise the budget, or treat the datasets as different",
///         _ => "check the input",
///     }
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum IsoErrorKind {
    /// The budget ran out before the answer was certain. [`IsoError::budget`] says which one it was.
    BudgetExceeded,
    /// A dataset has blank nodes at more than 2,147,483,647 positions of its quads, which is the most that a comparison can count.
    /// A larger budget does not help.
    Capacity,
    /// The comparison came to a state that it should never be in, so this crate has a defect. No datasets are known to cause
    /// it.
    ///
    /// The mapping that a comparison finds is checked at the end, and one that failed would give this error and no wrong answer.
    /// A larger budget does not help. Please report the datasets.
    Internal,
    /// A dataset holds an id that is not in the dictionary it was given with.
    UnknownTerm,
}

#[cfg(test)]
mod tests;
