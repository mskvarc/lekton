//! Taking over the terms of another dictionary.

use crate::{
    BlankScope,
    DatasetView,
    Dictionary,
    Quad,
    Remap,
    TermError,
    TermId,
    TermKind,
    dictionary::{limit::Full, used::UsedTerms},
};
use alloc::vec::Vec;

impl Dictionary {
    /// Adds every term of another dictionary, and says which id each of them has here.
    ///
    /// Every blank node of `other` becomes a new node, because blank nodes of two documents are different. RDF 1.1
    /// Semantics section 4.1 calls this a merge.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Document};
    ///
    /// fn gather(documents: &[Document]) -> anyhow::Result<(Dictionary, Vec<Dataset>)> {
    ///     let mut dictionary = Dictionary::new();
    ///     let mut datasets = Vec::new();
    ///     for document in documents {
    ///         let ids = dictionary.merge(document.dictionary())?;
    ///         datasets.push(ids.dataset(document.dataset())?);
    ///     }
    ///     Ok((dictionary, datasets))
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)). Terms that were added before stay.
    pub fn merge(&mut self, other: &Dictionary) -> Result<Remap, TermError> {
        self.limit.check_room(self.blanks, other.blanks).map_err(Full::error)?;
        let mut ids = Remap::of_all(other);
        for old in other.blank_nodes() {
            ids.add(old, self.fresh_blank()?);
        }
        self.copy_texts(other, ids)
    }

    /// Adds every term of a dictionary that holds another part of the same document.
    ///
    /// It differs from [`merge`](Dictionary::merge) in the blank nodes. A label that is in both scopes names one node,
    /// so a document can be read in parts, each with a dictionary and a scope of its own. `scope` learns the labels of
    /// `part_scope`. A blank node of `part` without a label becomes a new node.
    ///
    /// ```
    /// use lekton_rdf::{BlankScope, Dictionary};
    ///
    /// let (mut dictionary, mut scope) = (Dictionary::new(), BlankScope::new());
    /// let node = dictionary.blank(&mut scope, "b0")?;
    ///
    /// let (mut part, mut part_scope) = (Dictionary::new(), BlankScope::new());
    /// let same_node = part.blank(&mut part_scope, "b0")?;
    ///
    /// let ids = dictionary.merge_part(&mut scope, &part, &part_scope)?;
    /// assert_eq!(ids.term(same_node), Some(node));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The dictionary is full ([`Capacity`](crate::TermErrorKind::Capacity)), or a scope has a node that is not in
    /// its dictionary ([`UnknownTerm`](crate::TermErrorKind::UnknownTerm)). Terms that were added before stay.
    pub fn merge_part(&mut self, scope: &mut BlankScope, part: &Dictionary, part_scope: &BlankScope) -> Result<Remap, TermError> {
        self.check_scope(scope)?;
        part.check_scope(part_scope)?;
        if self.limit.check_room(self.blanks, part.blanks).is_err() {
            // Nodes that are here already need no room. They are counted only now, because that takes a search for each label.
            let joined: u32 = part_scope.iter().map(|(_, label)| u32::from(scope.get(label).is_some())).sum();
            self.limit.check_room(self.blanks, part.blanks.saturating_sub(joined)).map_err(Full::error)?;
        }
        let mut labels = part_scope.iter().peekable();
        let mut ids = Remap::of_all(part);
        for old in part.blank_nodes() {
            // The nodes of a scope are in the order of their ids, so the next label is that of this node or of a later one.
            let node = match labels.next_if(|(labelled, _)| *labelled == old) {
                Some((_, label)) => self.blank(scope, label)?,
                None => self.fresh_blank()?,
            };
            ids.add(old, node);
        }
        self.copy_texts(part, ids)
    }

    /// Adds the terms that the quads of `other` use, and gives the quads with their ids here. Every blank node becomes a new
    /// one.
    pub(crate) fn merge_quads(&mut self, other: DatasetView<'_>) -> Result<(Vec<Quad>, Remap), TermError> {
        if let Some(term) = other.unknown_term() {
            return Err(TermError::unknown(term));
        }
        let (quads, dictionary) = (other.dataset(), other.dictionary());
        let ids = self.copy_used(dictionary, &UsedTerms::new(dictionary, quads.iter().flat_map(Quad::terms)))?;
        Ok((ids.quads(quads)?, ids))
    }

    /// The blank nodes in the order of their ids.
    fn blank_nodes(&self) -> impl Iterator<Item = TermId> {
        let numbering = self.numbering;
        (0..self.blanks).filter_map(move |number| numbering.id(TermKind::Blank, number))
    }

    /// Adds the IRIs and the literals of `other`, whose blank nodes are in `ids` already.
    fn copy_texts(&mut self, other: &Dictionary, mut ids: Remap) -> Result<Remap, TermError> {
        for (number, iri) in (0..).zip(other.iris.iter()) {
            let new = self.copy_iri(iri).map_err(Full::error)?;
            if let Some(old) = other.numbering.id(TermKind::Iri, number) {
                ids.add(old, new);
            }
        }
        for (number, (lexical, reading)) in (0..).zip(other.literals.iter()) {
            let new = self.copy_literal(other, lexical, reading, &ids).map_err(Full::error)?;
            if let Some((old, new)) = other.numbering.id(TermKind::Literal, number).zip(new) {
                ids.add(old, new);
            }
        }
        Ok(ids)
    }
}
