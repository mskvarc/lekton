//! Leaving out the terms that are no longer used, and giving back free room.

use crate::{Dictionary, Remap, TermError, TermId, dictionary::used::UsedTerms};

impl Dictionary {
    /// A new dictionary with only the terms that are still in use, and the new id of each.
    ///
    /// A dictionary keeps the terms that no dataset uses any more, so one that serves changing data grows. `live` gives the
    /// ids to keep, repeats allowed. The datatype of a literal that is kept is kept too, and ids that are not in this
    /// dictionary are ignored.
    ///
    /// The ids from before mean nothing in the new dictionary. Every id that is held elsewhere has to go through the
    /// [`Remap`], which also converts a [`Dataset`](crate::Dataset) and a [`BlankScope`](crate::BlankScope).
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Quad, TermError};
    ///
    /// fn tidy(
    ///     dictionary: &Dictionary,
    ///     dataset: &Dataset,
    /// ) -> Result<(Dictionary, Dataset), TermError> {
    ///     let (smaller, ids) = dictionary.compact(dataset.iter().flat_map(Quad::terms))?;
    ///     let dataset = ids.dataset(dataset)?;
    ///     Ok((smaller, dataset))
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The new dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)). It has room for as much as this one, so that does
    /// not happen to terms that fitted here.
    pub fn compact(&self, live: impl IntoIterator<Item = TermId>) -> Result<(Dictionary, Remap), TermError> {
        let mut smaller = Dictionary::new();
        let ids = smaller.copy_used(self, &UsedTerms::new(self, live))?;
        Ok((smaller, ids))
    }

    /// Gives back memory that is kept free for more terms.
    ///
    /// A dictionary keeps some room free while terms are added, so that adding stays fast. After the last term of a large load
    /// this method gives it back. Every id stays as it is, and more terms can still be added. To leave out terms that nothing
    /// uses, take [`compact`](Dictionary::compact).
    ///
    /// ```
    /// use lekton_rdf::Dictionary;
    ///
    /// let mut dictionary = Dictionary::new();
    /// for number in 0..1_000 {
    ///     dictionary.iri(&format!("http://example.com/{number}"))?;
    /// }
    /// dictionary.shrink_to_fit();
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn shrink_to_fit(&mut self) {
        self.iris.shrink_to_fit(&self.hashing);
        self.literals.shrink_to_fit(&self.hashing);
        self.languages.shrink_to_fit(&self.hashing);
    }

    /// The bytes that are allocated and hold nothing.
    #[cfg(test)]
    pub(crate) fn free_room(&self) -> usize {
        self.iris.free_room() + self.literals.free_room() + self.languages.free_room()
    }
}

#[cfg(test)]
mod tests;
