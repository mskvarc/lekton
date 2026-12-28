//! Leaving out the terms that no quad uses, and giving back free room.

use crate::{Document, Remap, TermError};

impl Document {
    /// A new document with the same quads, without the terms that no quad uses. A blank node that no quad uses goes with
    /// its label, and the other labels stay.
    ///
    /// The terms of removed quads stay in the dictionary, so a document that lost many quads can be made smaller this way.
    /// The terms get new ids. An id that was taken from this document has to go through the [`Remap`] before it is used
    /// with the new one.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let unused = document.iri("http://example.com/unused")?;
    /// let list = document.iri("http://example.com/list")?;
    /// document.add(list, vocab::rdf::TYPE, vocab::rdf::LIST)?;
    ///
    /// let (compacted, ids) = document.compact()?;
    /// assert_eq!(compacted.to_string(), document.to_string());
    /// assert_eq!(ids.term(unused), None);
    /// assert!(ids.term(list).is_some());
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The new document is full ([`Capacity`](crate::TermErrorKind::Capacity)). It has room for as much as this one, so that does not
    /// happen to terms that fitted here.
    pub fn compact(&self) -> Result<(Document, Remap), TermError> {
        self.with_only(self.iter())
    }

    /// Gives back memory that is kept free for more terms, labels and quads.
    ///
    /// The document and its ids stay as they are. It takes time in proportion to the size of the document, which is well
    /// spent on one that stays as it is for a while. [`Dictionary::shrink_to_fit`](crate::Dictionary::shrink_to_fit) and
    /// [`Dataset::shrink_to_fit`](crate::Dataset::shrink_to_fit) do the same for one part.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let mut document = Document::new();
    /// let list = document.iri("http://example.com/list")?;
    /// document.add(list, vocab::rdf::TYPE, vocab::rdf::LIST)?;
    /// document.shrink_to_fit();
    /// assert_eq!(document.get_iri("http://example.com/list"), Some(list));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn shrink_to_fit(&mut self) {
        self.dictionary.shrink_to_fit();
        self.dataset.shrink_to_fit();
        self.blank_scope.shrink_to_fit();
    }
}

#[cfg(test)]
mod tests;
