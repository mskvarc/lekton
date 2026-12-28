//! Joining documents.

use crate::{DatasetView, Document, Remap, TermError};

impl Document {
    /// Adds every quad of another document or dataset and keeps the blank nodes of both apart.
    ///
    /// Every blank node of `other` becomes a new node without a label, even if both use the same label. RDF 1.1 Semantics
    /// section 4.1 calls this a merge.
    ///
    /// `other` is `&document`, or a view from [`Dataset::view`](crate::Dataset::view). A `&mut Document` or an `Arc<Document>` is passed as
    /// [`document.view()`](Document::view). Only the terms that a quad of `other` uses are taken over, and with a literal its
    /// datatype. The [`Remap`] gives the id that each of them has here, for a caller that holds ids of `other`, and `None`
    /// for its other terms.
    ///
    /// ```
    /// use lekton_rdf::{Document, vocab};
    ///
    /// let (mut all, mut other) = (Document::new(), Document::new());
    /// for document in [&mut all, &mut other] {
    ///     let node = document.blank("b0")?;
    ///     document.add(node, vocab::rdf::TYPE, vocab::rdf::LIST)?;
    /// }
    ///
    /// all.merge(&other)?;
    /// assert_eq!(all.len(), 2);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// To add only some statements of a document, merge a dataset of them. [`extract`](Document::extract) puts them into a new
    /// document instead.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Document, Pattern, TermError};
    ///
    /// fn add_about(target: &mut Document, source: &Document, iri: &str) -> Result<(), TermError> {
    ///     if let Some(subject) = source.get_iri(iri) {
    ///         let found: Dataset = source.scan(Pattern::ANY.subject(subject)).collect();
    ///         target.merge(found.view(source))?;
    ///     }
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)), or a quad of `other` has a term that is
    /// not in the dictionary of `other` ([`UnknownTerm`](crate::TermErrorKind::UnknownTerm)). No quad is added then.
    /// Terms that were added before the dictionary was full stay.
    pub fn merge<'a>(&mut self, other: impl Into<DatasetView<'a>>) -> Result<Remap, TermError> {
        let (quads, ids) = self.dictionary.merge_quads(other.into())?;
        self.dataset.extend(quads);
        Ok(ids)
    }
}
