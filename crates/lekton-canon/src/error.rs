//! What keeps a dataset from having a canonical form.

use crate::budget::Budget;
use core::{error::Error, fmt};
use lekton_rdf::TermId;

/// A dataset could not be canonicalized.
///
/// ```
/// use lekton_canon::{CanonErrorKind, Options};
///
/// // Each node looks like the other until the nodes around them are compared.
/// let document = lekton_nquads::parse(
///     "_:a <http://example.com/p> _:b .\n_:b <http://example.com/p> _:a .\n",
/// )?;
/// let refused = Options::new().budget(0).canonicalize(&document).err();
/// assert_eq!(
///     refused.map(|error| error.kind()),
///     Some(CanonErrorKind::BudgetExceeded)
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CanonError {
    /// What stopped the canonicalization.
    obstacle: Obstacle,
}

/// What stopped a canonicalization, with everything that belongs to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Obstacle {
    /// The budget of so many steps ran out.
    Budget(u64),
    /// This crate has a defect.
    Internal,
    /// The dataset holds this id, and its dictionary does not.
    Unknown(TermId),
}

impl CanonError {
    /// The error of a canonicalization that ended without a result and had this budget.
    pub(crate) const fn unfinished(budget: &Budget) -> CanonError {
        let obstacle = match budget.exceeded() {
            Some(steps) => Obstacle::Budget(steps),
            None => Obstacle::Internal,
        };
        CanonError { obstacle }
    }

    /// The error of a dataset with an id that its dictionary does not have.
    pub(crate) const fn unknown_term(term: TermId) -> CanonError {
        CanonError {
            obstacle: Obstacle::Unknown(term),
        }
    }

    /// What went wrong.
    ///
    /// ```
    /// use lekton_canon::{CanonError, CanonErrorKind};
    ///
    /// fn needs_more_steps(error: &CanonError) -> bool {
    ///     error.kind() == CanonErrorKind::BudgetExceeded
    /// }
    /// ```
    #[must_use]
    pub const fn kind(&self) -> CanonErrorKind {
        match self.obstacle {
            Obstacle::Budget(_) => CanonErrorKind::BudgetExceeded,
            Obstacle::Internal => CanonErrorKind::Internal,
            Obstacle::Unknown(_) => CanonErrorKind::UnknownTerm,
        }
    }

    /// The id that is not in the dictionary of the dataset, or `None` for an error of another kind than
    /// [`UnknownTerm`](CanonErrorKind::UnknownTerm).
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Triple, vocab};
    ///
    /// let mut dictionary = Dictionary::new();
    /// let alice = dictionary.iri("http://example.com/alice")?;
    /// let dataset = Dataset::from_iter([Triple::new(alice, vocab::rdf::TYPE, vocab::rdf::LIST)?]);
    ///
    /// let wrong_dictionary = Dictionary::new();
    /// let refused = lekton_canon::canonicalize(dataset.view(&wrong_dictionary)).err();
    /// assert_eq!(refused.and_then(|error| error.term()), Some(alice));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn term(&self) -> Option<TermId> {
        match self.obstacle {
            Obstacle::Budget(_) | Obstacle::Internal => None,
            Obstacle::Unknown(term) => Some(term),
        }
    }

    /// The number of steps of the budget that ran out, or `None` for an error of another kind than
    /// [`BudgetExceeded`](CanonErrorKind::BudgetExceeded).
    ///
    /// The default budget depends on the size of the dataset, so this is where a caller learns it. For data from a source you
    /// trust, it is the number to start from.
    ///
    /// ```
    /// use lekton_canon::{CanonError, Canonical, Options};
    /// use lekton_rdf::Document;
    ///
    /// /// Tries again with ten times as many steps.
    /// fn canonicalize_patiently(document: &Document) -> Result<Canonical, CanonError> {
    ///     let options = Options::new();
    ///     options
    ///         .canonicalize(document)
    ///         .or_else(|error| match error.budget() {
    ///             Some(steps) => options
    ///                 .budget(steps.saturating_mul(10))
    ///                 .canonicalize(document),
    ///             None => Err(error),
    ///         })
    /// }
    /// # canonicalize_patiently(&Document::new())?;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn budget(&self) -> Option<u64> {
        match self.obstacle {
            Obstacle::Budget(steps) => Some(steps),
            Obstacle::Internal | Obstacle::Unknown(_) => None,
        }
    }
}

impl fmt::Display for CanonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.obstacle {
            Obstacle::Budget(steps) => write!(
                f,
                "labelling the blank nodes of the dataset needs more than the budget of {steps} steps, which `Options::budget` sets"
            ),
            Obstacle::Internal => f.write_str("the canonicalization broke off because of a defect in the library, which no budget makes up for"),
            Obstacle::Unknown(_) => f.write_str("the dataset has a term that is not in its dictionary"),
        }
    }
}

impl Error for CanonError {}

/// Why a dataset could not be canonicalized.
///
/// The enum is non-exhaustive, because a later release can tell more cases apart. An error that has one of these kinds today can
/// then get a new one.
///
/// ```
/// use lekton_canon::CanonErrorKind;
///
/// fn advice(kind: CanonErrorKind) -> &'static str {
///     match kind {
///         CanonErrorKind::BudgetExceeded => {
///             "reject the dataset, or raise the budget if you trust its source"
///         }
///         _ => "check the input",
///     }
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum CanonErrorKind {
    /// The dataset needs more work than the budget allows (RDFC-1.0 section 7.1), which [`Options::budget`] changes.
    ///
    /// The dataset is made to take long, or it holds a long list or many nodes that look alike and are nested or all linked to
    /// each other. The [crate docs](crate#honest-data-that-needs-many-steps) say when that happens to honest data and what to
    /// do.
    ///
    /// [`Options::budget`]: crate::Options::budget
    BudgetExceeded,
    /// The algorithm came to a state that it should never be in, so this crate has a defect. No dataset is known to cause it.
    ///
    /// A larger budget does not help. Please report the dataset.
    Internal,
    /// The dataset holds an id that is not in the dictionary it was given with.
    UnknownTerm,
}

#[cfg(test)]
mod tests;
