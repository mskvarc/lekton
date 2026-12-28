//! The settings of a canonicalization.

use crate::{CanonError, Canonical, HashAlgorithm, budget::Limit, canonicalization::canonicalize};
use lekton_rdf::DatasetView;

/// A canonicalization with settings of the caller's choice.
///
/// [`Options::new`] has the settings that [`canonicalize`](crate::canonicalize) uses. Each setter changes one of them
/// and returns the options, and [`Options::canonicalize`] runs the algorithm.
///
/// ```
/// use lekton_canon::{HashAlgorithm, Options};
///
/// let document = lekton_nquads::parse("_:a <http://xmlns.com/foaf/0.1/knows> _:b .")?;
/// let canonical = Options::new()
///     .hash_algorithm(HashAlgorithm::Sha384)
///     .canonicalize(&document)?;
/// assert_eq!(canonical.hash().as_bytes().len(), 48);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct Options {
    /// The hash function inside the algorithm and of the result.
    hash_algorithm: HashAlgorithm,
    /// The steps a canonicalization may take.
    budget: Limit,
}

impl Options {
    /// The default settings, which are SHA-256 and a budget that stops hostile data of up to a megabyte within about a second on
    /// a current processor. It grows with the size of the dataset.
    ///
    /// Honest data can reach it too, above all lists with more than about a thousand blank nodes. The
    /// [crate docs](crate#honest-data-that-needs-many-steps) say which and what to do then.
    ///
    /// ```
    /// use lekton_canon::Options;
    ///
    /// let canonical = Options::new().canonicalize(&lekton_rdf::Document::new())?;
    /// assert_eq!(canonical.as_str(), "");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn new() -> Options {
        Options {
            hash_algorithm: HashAlgorithm::Sha256,
            budget: Limit::Default,
        }
    }

    /// Sets the hash function that the algorithm uses to tell blank nodes apart, which is also the one of
    /// [`Canonical::hash`].
    ///
    /// The labels of the blank nodes depend on it, so two canonical forms can be compared only if they were computed with
    /// the same function.
    ///
    /// ```
    /// use lekton_canon::{HashAlgorithm, Options};
    ///
    /// let options = Options::new().hash_algorithm(HashAlgorithm::Sha512);
    /// ```
    #[must_use]
    pub const fn hash_algorithm(self, algorithm: HashAlgorithm) -> Options {
        Options {
            hash_algorithm: algorithm,
            budget: self.budget,
        }
    }

    /// Limits the steps the canonicalization may take before it gives up.
    ///
    /// A step is a small unit of work whose exact size is not specified. Every run of the Hash N-Degree Quads algorithm
    /// (RDFC-1.0 section 4.8) and every order of look-alike nodes that it tries takes steps, so the budget bounds the time
    /// for any dataset. Blank nodes that differ at first sight need few steps. A list whose cells look alike needs steps with the
    /// square of its length, so twice as many points of a line take four times the budget. Isomorphic datasets can need a
    /// different number, because it depends on the order in which nodes that look alike are tried.
    ///
    /// If the budget runs out, [`CanonError::budget`] returns it.
    ///
    /// ```
    /// use lekton_canon::Options;
    ///
    /// let strict = Options::new().budget(1_000);
    /// ```
    #[must_use]
    pub const fn budget(self, steps: u64) -> Options {
        Options {
            hash_algorithm: self.hash_algorithm,
            budget: Limit::Steps(steps),
        }
    }

    /// Takes the limit away.
    ///
    /// The time can then grow exponentially with the size of the dataset, so never use it on data that comes from someone
    /// else.
    ///
    /// ```
    /// use lekton_canon::Options;
    ///
    /// let patient = Options::new().unbounded();
    /// ```
    #[must_use]
    pub const fn unbounded(self) -> Options {
        Options {
            hash_algorithm: self.hash_algorithm,
            budget: Limit::Steps(u64::MAX),
        }
    }

    /// The canonical form of a dataset, as [`canonicalize`](crate::canonicalize) gives it.
    ///
    /// ```
    /// use lekton_canon::Options;
    ///
    /// let document = lekton_nquads::parse("_:a <http://xmlns.com/foaf/0.1/knows> _:b .")?;
    /// println!("{}", Options::new().budget(1_000).canonicalize(&document)?);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The budget ran out, or the dataset holds an id that is not in its dictionary. [`CanonErrorKind`](crate::CanonErrorKind)
    /// has every kind.
    pub fn canonicalize<'a>(&self, dataset: impl Into<DatasetView<'a>>) -> Result<Canonical, CanonError> {
        canonicalize(dataset.into(), self.hash_algorithm, self.budget)
    }
}

/// [`Options::new`].
impl Default for Options {
    fn default() -> Options {
        Options::new()
    }
}
