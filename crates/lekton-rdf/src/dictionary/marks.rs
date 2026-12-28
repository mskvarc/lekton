//! Marks on the terms of a dictionary.

use crate::{Dictionary, TermId, TermKind, dictionary::numbering::Numbering};
use alloc::{vec, vec::Vec};

/// A mark for each term of a dictionary, by kind and number.
pub(super) struct Marks {
    /// Which ids the terms have.
    numbering: Numbering,
    /// The IRIs that are not built in.
    iris: Vec<bool>,
    /// The blank nodes.
    blanks: Vec<bool>,
    /// The literals.
    literals: Vec<bool>,
}

impl Marks {
    /// Marks the terms of `live` that `dictionary` has, and the datatypes of the literals among them.
    pub(super) fn new(dictionary: &Dictionary, live: impl Iterator<Item = TermId>) -> Marks {
        let mut marks = Marks {
            numbering: dictionary.numbering,
            iris: vec![false; dictionary.iris.len()],
            blanks: vec![false; dictionary.blanks as usize],
            literals: vec![false; dictionary.literals.len()],
        };
        live.for_each(|id| {
            marks.set(id);
            if let Some(datatype) = dictionary.datatype(id) {
                marks.set(datatype);
            }
        });
        marks
    }

    /// Marks one term. An id that the dictionary does not have and a built-in IRI have no mark to set.
    fn set(&mut self, id: TermId) {
        let marks = match id.kind() {
            TermKind::Iri => &mut self.iris,
            TermKind::Blank => &mut self.blanks,
            TermKind::Literal => &mut self.literals,
        };
        if let Some(mark) = self.numbering.number(id).and_then(|number| marks.get_mut(number as usize)) {
            *mark = true;
        }
    }

    /// The marked terms in the order of their ids.
    pub(super) fn into_ids(self) -> Vec<TermId> {
        let kinds = [(TermKind::Iri, self.iris), (TermKind::Blank, self.blanks), (TermKind::Literal, self.literals)];
        let marked = kinds.into_iter().flat_map(|(kind, marks)| {
            let numbers = (0..).zip(marks).filter_map(|(number, is_marked)| is_marked.then_some(number));
            numbers.filter_map(move |number| self.numbering.id(kind, number))
        });
        marked.collect()
    }
}
