//! The orders in which a dataset keeps its quads.

use crate::dataset::order::Order;
use core::{fmt, ops::BitOr};

/// The orders in which a [`Dataset`](crate::Dataset) is asked to keep its quads.
///
/// The orders are a request. Every choice gives the same answers to every query. Each order takes memory and time when
/// quads are added, and makes the queries fast that fix the positions the order starts with. An order is named after its
/// positions, so [`POSG`](Indexes::POSG) serves patterns with a predicate, or with a predicate and an object.
///
/// The default suits a dataset that is queried, and [`MINIMAL`](Indexes::MINIMAL) one that is only built and written. Which
/// orders these two have can change with a minor release.
///
/// ```
/// use lekton_rdf::{Dataset, Indexes};
///
/// let dataset = Dataset::with_indexes(Indexes::SPOG | Indexes::POSG);
/// assert!(dataset.indexes().contains(Indexes::POSG));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Indexes(u8);

impl Indexes {
    /// Subject, predicate, object, graph.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::SPOG);
    /// assert!(dataset.indexes().contains(Indexes::SPOG));
    /// ```
    pub const SPOG: Indexes = Indexes(1);

    /// Predicate, object, subject, graph.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::POSG);
    /// assert!(dataset.indexes().contains(Indexes::POSG));
    /// ```
    pub const POSG: Indexes = Indexes(1 << 1);

    /// Object, subject, predicate, graph.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::OSPG);
    /// assert!(dataset.indexes().contains(Indexes::OSPG));
    /// ```
    pub const OSPG: Indexes = Indexes(1 << 2);

    /// Graph, subject, predicate, object.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::GSPO);
    /// assert!(dataset.indexes().contains(Indexes::GSPO));
    /// ```
    pub const GSPO: Indexes = Indexes(1 << 3);

    /// Graph, predicate, object, subject.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::GPOS);
    /// assert!(dataset.indexes().contains(Indexes::GPOS));
    /// ```
    pub const GPOS: Indexes = Indexes(1 << 4);

    /// Graph, object, subject, predicate.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::GOSP);
    /// assert!(dataset.indexes().contains(Indexes::GOSP));
    /// ```
    pub const GOSP: Indexes = Indexes(1 << 5);

    /// As few orders as possible, for a dataset that is built, iterated and written, and seldom queried.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::MINIMAL);
    /// assert!(dataset.is_empty());
    /// ```
    pub const MINIMAL: Indexes = Indexes::SPOG;

    /// Every order there is.
    ///
    /// ```
    /// use lekton_rdf::Indexes;
    ///
    /// assert!(Indexes::ALL.contains(Indexes::default()));
    /// ```
    pub const ALL: Indexes = Indexes(0b11_1111);

    /// The orders of both, as `|` gives them. This form works in a constant.
    ///
    /// ```
    /// use lekton_rdf::Indexes;
    ///
    /// const BY_GRAPH: Indexes = Indexes::GSPO.union(Indexes::GPOS);
    /// assert_eq!(BY_GRAPH, Indexes::GSPO | Indexes::GPOS);
    /// ```
    #[must_use]
    pub const fn union(self, other: Indexes) -> Indexes {
        Indexes(self.0 | other.0)
    }

    /// Whether every order of `other` is here.
    ///
    /// ```
    /// use lekton_rdf::Indexes;
    ///
    /// assert!(Indexes::ALL.contains(Indexes::SPOG | Indexes::GOSP));
    /// assert!(!Indexes::SPOG.contains(Indexes::POSG));
    /// ```
    #[must_use]
    pub const fn contains(self, other: Indexes) -> bool {
        self.0 & other.0 == other.0
    }
}

/// The orders for a dataset that is queried.
impl Default for Indexes {
    fn default() -> Indexes {
        Indexes::SPOG.union(Indexes::POSG).union(Indexes::OSPG).union(Indexes::GSPO)
    }
}

/// Shows the names of the orders.
impl fmt::Debug for Indexes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(Order::ALL.into_iter().filter(|order| order.is_in(*self))).finish()
    }
}

/// The orders of both.
impl BitOr for Indexes {
    type Output = Indexes;

    fn bitor(self, other: Indexes) -> Indexes {
        self.union(other)
    }
}
