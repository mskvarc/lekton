//! Sets of quads and what can be asked of them.

mod edit;
pub(crate) mod graph_view;
pub(crate) mod indexes;
pub(crate) mod order;
pub(crate) mod plan;
mod query;
pub(crate) mod row;
pub(crate) mod rows;
pub(crate) mod stretch;
pub(crate) mod view;

use crate::{
    Indexes,
    dataset::{order::Order, rows::Rows},
};
use core::fmt;

/// A set of quads (RDF 1.1 Concepts section 4).
///
/// A dataset holds the triples of one default graph and of any number of named graphs. It is a set, so adding a quad
/// that is there and removing one that is not change nothing. It holds ids and not terms, so all its quads and every
/// quad and pattern given to it have to belong to one [`Dictionary`](crate::Dictionary). A dataset on its own cannot check
/// that. [`TermId`](crate::TermId) says what follows from a mistake.
///
/// Iterating a dataset twice without a change in between gives the same order. The order itself is not specified and can
/// change between releases.
///
/// `Dataset` has no `==`, because equal ids of two dictionaries do not name equal terms.
/// [`iso::isomorphic`](crate::iso::isomorphic) compares what two datasets say.
///
/// ```
/// use lekton_rdf::{Dataset, Dictionary, Pattern, Triple, vocab};
///
/// let mut dictionary = Dictionary::new();
/// let alice = dictionary.iri("http://example.com/alice")?;
/// let name = dictionary.iri("http://xmlns.com/foaf/0.1/name")?;
/// let text = dictionary.literal("Alice", vocab::xsd::STRING)?;
///
/// let mut dataset = Dataset::new();
/// assert!(dataset.insert(Triple::new(alice, name, text)?));
/// assert_eq!(
///     dataset.objects(Pattern::ANY.subject(alice)).next(),
///     Some(text)
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, Default)]
pub struct Dataset {
    /// The orders that are kept, which are never none.
    indexes: Indexes,
    /// The quads in each of these orders.
    rows: Rows,
}

impl Dataset {
    /// An empty dataset with the default [`Indexes`].
    ///
    /// ```
    /// use lekton_rdf::Dataset;
    ///
    /// assert!(Dataset::new().is_empty());
    /// ```
    #[must_use]
    pub fn new() -> Dataset {
        Dataset::default()
    }

    /// An empty dataset that keeps its quads in the given orders.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// let dataset = Dataset::with_indexes(Indexes::MINIMAL);
    /// assert_eq!(dataset.indexes(), Indexes::MINIMAL);
    /// ```
    #[must_use]
    pub fn with_indexes(indexes: Indexes) -> Dataset {
        Dataset {
            indexes,
            rows: Rows::default(),
        }
    }

    /// The orders that the dataset was asked to keep.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Indexes};
    ///
    /// assert_eq!(Dataset::new().indexes(), Indexes::default());
    /// ```
    #[must_use]
    pub fn indexes(&self) -> Indexes {
        self.indexes
    }

    /// The number of quads in all graphs together.
    ///
    /// ```
    /// use lekton_rdf::Dataset;
    ///
    /// assert_eq!(Dataset::new().len(), 0);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.get(self.first_order()).len()
    }

    /// Whether no graph holds a triple.
    ///
    /// ```
    /// use lekton_rdf::Dataset;
    ///
    /// assert!(Dataset::new().is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.get(self.first_order()).is_empty()
    }

    /// The first of the orders that are kept.
    fn first_order(&self) -> Order {
        let earlier = |first: Order, order: Order| if order.is_in(self.indexes) { order } else { first };
        Order::ALL.into_iter().rev().fold(Order::Spog, earlier)
    }
}

// A derive would print every row.
/// Shows the orders and the number of quads.
impl fmt::Debug for Dataset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dataset")
            .field("indexes", &self.indexes)
            .field("quads", &self.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
