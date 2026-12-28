//! Patterns that select quads.

mod matching;
pub(crate) mod slot;

use crate::{GraphSlot, Slot};

/// Which quads to select, with one [`Slot`] for each position.
///
/// A pattern starts as [`Pattern::ANY`], which every quad matches, and each setter narrows one position. A setter takes
/// a term directly.
///
/// ```
/// use lekton_rdf::{Document, Pattern, vocab};
///
/// fn print_people(document: &Document) {
///     let Some(person) = document.get_iri("http://xmlns.com/foaf/0.1/Person") else {
///         return;
///     };
///     let people = Pattern::ANY.predicate(vocab::rdf::TYPE).object(person);
///     for quad in document.scan(people) {
///         println!("{}", quad.subject().display(document));
///     }
/// }
/// ```
///
/// The graph is part of a pattern like the other positions. Without a call to [`graph`](Pattern::graph) the quads of
/// every graph match, the default graph included. [`default_graph`](Pattern::default_graph) asks for the default graph alone.
///
/// A setter takes a term and not an `Option`, so a term that [`Document::get_iri`](crate::Document::get_iri) looked for is
/// unwrapped first. If it is not there, no quad matches. The setters are not `const fn`, so a pattern for more than one
/// place is returned by a function and not kept in a constant.
///
/// Calling a setter again replaces what the earlier call asked for. [`subject_slot`](Pattern::subject_slot) and its
/// siblings give what each position asks for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pattern {
    /// What the subject has to be.
    subject: Slot,
    /// What the predicate has to be.
    predicate: Slot,
    /// What the object has to be.
    object: Slot,
    /// Which graph has to hold the statement.
    graph: GraphSlot,
}

impl Pattern {
    /// The pattern that every quad matches.
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern};
    ///
    /// let document = Document::new();
    /// for predicate in document.predicates(Pattern::ANY) {
    ///     println!("{}", predicate.display(&document));
    /// }
    /// ```
    pub const ANY: Pattern = Pattern {
        subject: Slot::Any,
        predicate: Slot::Any,
        object: Slot::Any,
        graph: GraphSlot::Any,
    };

    /// Narrows the subject to a term or a [`Slot`].
    ///
    /// ```
    /// use lekton_rdf::{Document, Pattern};
    ///
    /// fn count_about(document: &Document, iri: &str) -> usize {
    ///     document.get_iri(iri).map_or(0, |subject| {
    ///         document.scan(Pattern::ANY.subject(subject)).count()
    ///     })
    /// }
    /// ```
    #[must_use]
    pub fn subject(self, slot: impl Into<Slot>) -> Pattern {
        Pattern { subject: slot.into(), ..self }
    }

    /// Narrows the predicate to a term or a [`Slot`].
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, vocab};
    ///
    /// let dataset = Dataset::new();
    /// assert_eq!(
    ///     dataset
    ///         .scan(Pattern::ANY.predicate(vocab::rdfs::LABEL))
    ///         .count(),
    ///     0
    /// );
    /// ```
    #[must_use]
    pub fn predicate(self, slot: impl Into<Slot>) -> Pattern {
        Pattern {
            predicate: slot.into(),
            ..self
        }
    }

    /// Narrows the object to a term or a [`Slot`].
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, vocab};
    ///
    /// let dataset = Dataset::new();
    /// assert_eq!(
    ///     dataset.scan(Pattern::ANY.object(vocab::rdf::NIL)).count(),
    ///     0
    /// );
    /// ```
    #[must_use]
    pub fn object(self, slot: impl Into<Slot>) -> Pattern {
        Pattern { object: slot.into(), ..self }
    }

    /// Narrows the graph to a named graph, to the [`GraphName`](crate::GraphName) of a quad or of a graph, or to a
    /// [`GraphSlot`].
    ///
    /// ```
    /// use lekton_rdf::{Document, GraphSlot, Pattern};
    ///
    /// fn print_graph(document: &Document, name: &str) {
    ///     let Some(name) = document.get_iri(name) else {
    ///         return;
    ///     };
    ///     for quad in document.scan(Pattern::ANY.graph(name)) {
    ///         println!("{}", quad.display(document));
    ///     }
    /// }
    ///
    /// // Every graph but the default graph.
    /// let document = Document::new();
    /// let in_named_graphs = document.scan(Pattern::ANY.graph(GraphSlot::AnyNamed));
    /// assert_eq!(in_named_graphs.count(), 0);
    /// ```
    #[must_use]
    pub fn graph(self, slot: impl Into<GraphSlot>) -> Pattern {
        Pattern { graph: slot.into(), ..self }
    }

    /// Narrows the graph to the default graph, as [`GraphSlot::Default`] does.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, vocab};
    ///
    /// let typed = Pattern::ANY.predicate(vocab::rdf::TYPE).default_graph();
    /// assert_eq!(Dataset::new().scan(typed).count(), 0);
    /// ```
    #[must_use]
    pub const fn default_graph(self) -> Pattern {
        Pattern {
            graph: GraphSlot::Default,
            ..self
        }
    }

    /// What the pattern asks of the subject.
    ///
    /// ```
    /// use lekton_rdf::{Pattern, Slot, vocab};
    ///
    /// let empty_list = Pattern::ANY.subject(vocab::rdf::NIL);
    /// assert_eq!(empty_list.subject_slot(), Slot::Is(vocab::rdf::NIL));
    /// ```
    #[must_use]
    pub const fn subject_slot(self) -> Slot {
        self.subject
    }

    /// What the pattern asks of the predicate.
    ///
    /// ```
    /// use lekton_rdf::{Pattern, Slot, vocab};
    ///
    /// let typed = Pattern::ANY.predicate(vocab::rdf::TYPE);
    /// assert_eq!(typed.predicate_slot(), Slot::Is(vocab::rdf::TYPE));
    /// ```
    #[must_use]
    pub const fn predicate_slot(self) -> Slot {
        self.predicate
    }

    /// What the pattern asks of the object.
    ///
    /// ```
    /// use lekton_rdf::{Pattern, Slot};
    ///
    /// assert_eq!(Pattern::ANY.object_slot(), Slot::Any);
    /// ```
    #[must_use]
    pub const fn object_slot(self) -> Slot {
        self.object
    }

    /// What the pattern asks of the graph.
    ///
    /// ```
    /// use lekton_rdf::{GraphSlot, Pattern};
    ///
    /// assert_eq!(Pattern::ANY.graph_slot(), GraphSlot::Any);
    /// assert_eq!(
    ///     Pattern::ANY.default_graph().graph_slot(),
    ///     GraphSlot::Default
    /// );
    /// ```
    #[must_use]
    pub const fn graph_slot(self) -> GraphSlot {
        self.graph
    }
}

/// [`Pattern::ANY`].
impl Default for Pattern {
    fn default() -> Pattern {
        Pattern::ANY
    }
}

#[cfg(test)]
mod tests;
