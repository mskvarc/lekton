//! Adding and removing quads.

use crate::{Dataset, Indexes, Pattern, Quad, Triple};
use alloc::vec::Vec;

/// How many quads a pass over the dataset visits in the time that finding the place of one takes.
const PASS_COST: usize = 32;

impl Dataset {
    /// Adds a quad, or a [`Triple`] to the default graph, and says whether it is new.
    ///
    /// Many statements at once are added with [`extend`](Extend::extend).
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Triple, vocab};
    ///
    /// let mut dataset = Dataset::new();
    /// let triple = Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
    /// assert!(dataset.insert(triple));
    /// assert!(!dataset.insert(triple));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn insert(&mut self, statement: impl Into<Quad>) -> bool {
        self.rows.insert(self.indexes, statement.into())
    }

    /// Removes a quad, and says whether it was there.
    ///
    /// A [`Triple`] means the statement of the default graph, as [`Document::remove`](crate::Document::remove) explains.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Triple, vocab};
    ///
    /// let triple = Triple::new(vocab::rdfs::LABEL, vocab::rdf::TYPE, vocab::rdf::PROPERTY)?;
    /// let mut dataset = Dataset::from_iter([triple]);
    /// assert!(dataset.remove(triple));
    /// assert!(dataset.is_empty());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn remove(&mut self, statement: impl Into<Quad>) -> bool {
        self.rows.remove(self.indexes, statement.into())
    }

    /// Removes every quad that matches a pattern, and says how many there were.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, Triple, vocab};
    ///
    /// let mut dataset = Dataset::from_iter([Triple::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    /// )?]);
    /// assert_eq!(
    ///     dataset.remove_matching(Pattern::ANY.subject(vocab::rdfs::LABEL)),
    ///     1
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn remove_matching(&mut self, pattern: Pattern) -> usize {
        let matching: Vec<Quad> = self.scan(pattern).collect();
        if self.is_large_part(matching.len()) {
            self.rows.retain(self.indexes, |quad| !pattern.matches(quad));
        } else {
            for quad in &matching {
                self.rows.remove(self.indexes, *quad);
            }
        }
        matching.len()
    }

    /// Gives back memory that is kept free for more quads.
    ///
    /// Quads that were inserted or removed one at a time leave free room between them. This method packs all of them anew,
    /// which takes time in proportion to their number, so it is for a dataset that stays as it is for a while. One that was
    /// filled with a single [`extend`](Extend::extend) has little to give back.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Triple, vocab};
    ///
    /// let mut dataset = Dataset::new();
    /// for class in [vocab::rdf::LIST, vocab::rdf::BAG, vocab::rdf::SEQ] {
    ///     dataset.insert(Triple::new(class, vocab::rdf::TYPE, vocab::rdfs::CLASS)?);
    /// }
    /// dataset.shrink_to_fit();
    /// assert_eq!(dataset.len(), 3);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn shrink_to_fit(&mut self) {
        self.rows.pack(self.indexes);
    }

    /// Whether going through the whole dataset once costs less than finding the place of `count` quads one by one.
    fn is_large_part(&self, count: usize) -> bool {
        count.saturating_mul(PASS_COST) >= self.len()
    }

    /// The dataset of some quads that keeps these orders.
    pub(crate) fn with_quads(indexes: Indexes, quads: &[Quad]) -> Dataset {
        let mut dataset = Dataset::with_indexes(indexes);
        dataset.rows.merge(indexes, quads);
        dataset
    }
}

/// Adds many quads at once.
impl Extend<Quad> for Dataset {
    fn extend<I: IntoIterator<Item = Quad>>(&mut self, quads: I) {
        let quads: Vec<Quad> = quads.into_iter().collect();
        if self.is_large_part(quads.len()) {
            self.rows.merge(self.indexes, &quads);
        } else {
            for quad in quads {
                self.rows.insert(self.indexes, quad);
            }
        }
    }
}

/// Adds many triples to the default graph at once.
impl Extend<Triple> for Dataset {
    fn extend<I: IntoIterator<Item = Triple>>(&mut self, triples: I) {
        self.extend(triples.into_iter().map(Quad::from));
    }
}

/// A dataset with the default [`Indexes`].
impl FromIterator<Quad> for Dataset {
    fn from_iter<I: IntoIterator<Item = Quad>>(quads: I) -> Dataset {
        let quads: Vec<Quad> = quads.into_iter().collect();
        Dataset::with_quads(Indexes::default(), &quads)
    }
}

/// A dataset with the default [`Indexes`], whose default graph holds the triples.
impl FromIterator<Triple> for Dataset {
    fn from_iter<I: IntoIterator<Item = Triple>>(triples: I) -> Dataset {
        triples.into_iter().map(Quad::from).collect()
    }
}

#[cfg(test)]
mod tests;
