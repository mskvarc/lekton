//! The settings of a comparison.

use crate::{
    DatasetView,
    iso::{Bijection, IsoError, budget::Limit, comparison::compare},
};

/// A comparison with settings of the caller's choice.
///
/// [`Options::new`] has the settings that [`iso::isomorphic`](crate::iso::isomorphic) uses. Each setter changes one of
/// them and returns the options, and [`isomorphic`](Options::isomorphic) and [`bijection`](Options::bijection) run the
/// comparison.
///
/// ```
/// use lekton_rdf::{Document, iso, iso::IsoErrorKind};
///
/// let (first, second) = (Document::new(), Document::new());
/// match iso::Options::new()
///     .budget(10_000)
///     .isomorphic(&first, &second)
/// {
///     Ok(true) => println!("the same"),
///     Ok(false) => println!("different"),
///     Err(error) if error.kind() == IsoErrorKind::BudgetExceeded => println!("too hard to tell"),
///     Err(error) => return Err(error.into()),
/// }
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct Options {
    /// The steps a comparison may take.
    budget: Limit,
}

impl Options {
    /// The default settings, with a budget that is enough for almost all documents, however large, and ends the comparison of
    /// hostile ones. It grows with the input, so a caller who needs a fixed limit sets a [`budget`](Options::budget).
    ///
    /// ```
    /// use lekton_rdf::{Document, iso};
    ///
    /// assert!(iso::Options::new().isomorphic(&Document::new(), &Document::new())?);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub const fn new() -> Options {
        Options { budget: Limit::Default }
    }

    /// Limits the steps the comparison may take before it gives up.
    ///
    /// A step is a small unit of work whose exact size is not specified. More quads that hold blank nodes, and more
    /// nodes that look alike, need more steps.
    ///
    /// The comparison takes at most a time that grows in proportion to the number of steps, and before the first step a time
    /// that grows with the input like that for reading it. A step takes longer in large datasets, because the memory that it
    /// needs is then rarely in the cache of the processor. As a rough guide, that is some nanoseconds for thousands of quads
    /// and some tens of nanoseconds for millions.
    ///
    /// ```
    /// use lekton_rdf::iso;
    ///
    /// let strict = iso::Options::new().budget(1_000);
    /// ```
    #[must_use]
    pub const fn budget(self, steps: u64) -> Options {
        Options { budget: Limit::Steps(steps) }
    }

    /// Takes the limit away.
    ///
    /// The time for a comparison can then grow exponentially with the size of the input, so never use it on data that
    /// comes from someone else.
    ///
    /// One limit stays. Datasets that use blank nodes more than 2,147,483,647 times each, counted at every position of every
    /// quad, cannot be compared and get an error of the kind [`Capacity`](crate::iso::IsoErrorKind::Capacity).
    ///
    /// ```
    /// use lekton_rdf::iso;
    ///
    /// let patient = iso::Options::new().unbounded();
    /// ```
    #[must_use]
    pub const fn unbounded(self) -> Options {
        Options { budget: Limit::None }
    }

    /// Whether two datasets are isomorphic, as [`iso::isomorphic`](crate::iso::isomorphic) says it.
    ///
    /// ```
    /// use lekton_rdf::{Document, iso};
    ///
    /// let (first, second) = (Document::new(), Document::new());
    /// assert!(
    ///     iso::Options::new()
    ///         .unbounded()
    ///         .isomorphic(&first, &second)?
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The budget ran out, or a dataset holds an id that is not in its dictionary. [`IsoErrorKind`](crate::iso::IsoErrorKind) has
    /// every kind.
    pub fn isomorphic<'a, 'b>(&self, first: impl Into<DatasetView<'a>>, second: impl Into<DatasetView<'b>>) -> Result<bool, IsoError> {
        Ok(self.bijection(first, second)?.is_some())
    }

    /// The mapping of blank nodes that turns `from` into `to`, as [`iso::bijection`](crate::iso::bijection) gives it.
    ///
    /// ```
    /// use lekton_rdf::{Document, iso};
    ///
    /// let (from, to) = (Document::new(), Document::new());
    /// assert!(
    ///     iso::Options::new()
    ///         .budget(1_000)
    ///         .bijection(&from, &to)?
    ///         .is_some()
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The budget ran out, or a dataset holds an id that is not in its dictionary. [`IsoErrorKind`](crate::iso::IsoErrorKind) has
    /// every kind.
    pub fn bijection<'a, 'b>(&self, from: impl Into<DatasetView<'a>>, to: impl Into<DatasetView<'b>>) -> Result<Option<Bijection>, IsoError> {
        compare(from.into(), to.into(), self.budget)
    }
}

/// [`Options::new`].
impl Default for Options {
    fn default() -> Options {
        Options::new()
    }
}
