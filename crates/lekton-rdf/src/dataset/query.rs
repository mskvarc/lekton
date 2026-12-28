//! Asking for quads, terms and graphs.

use crate::{
    Dataset,
    GraphName,
    GraphView,
    Pattern,
    Position,
    Quad,
    dataset::{plan::Plan, row::Row},
    iter::{Graphs, Scan, Terms},
};

impl Dataset {
    /// Whether the dataset holds a quad, or a [`Triple`](crate::Triple) in the default graph. [`GraphView::contains`] asks
    /// any graph for a triple.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, GraphName, Quad, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// assert!(Dataset::from_iter([quad]).contains(quad));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn contains(&self, statement: impl Into<Quad>) -> bool {
        let order = self.first_order();
        self.rows.get(order).contains(&Row::new(order, statement.into()))
    }

    /// Every quad of every graph, each once. `for quad in &dataset` does the same.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, GraphName};
    ///
    /// fn count_named(dataset: &Dataset) -> usize {
    ///     dataset
    ///         .iter()
    ///         .filter(|quad| quad.graph() != GraphName::Default)
    ///         .count()
    /// }
    /// assert_eq!(count_named(&Dataset::new()), 0);
    /// ```
    #[must_use]
    pub fn iter(&self) -> Scan<'_> {
        self.scan(Pattern::ANY)
    }

    /// The quads that match a pattern, each once.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Dictionary, Pattern};
    ///
    /// fn print_about(dataset: &Dataset, dictionary: &Dictionary, iri: &str) {
    ///     let Some(subject) = dictionary.get_iri(iri) else {
    ///         return;
    ///     };
    ///     for quad in dataset.scan(Pattern::ANY.subject(subject)) {
    ///         println!("{}", quad.display(dictionary));
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn scan(&self, pattern: Pattern) -> Scan<'_> {
        Scan::new(&self.rows, Plan::new(self.indexes, pattern, None))
    }

    /// The scan that gives no quad, for a query that none can match.
    pub(crate) fn scan_nothing(&self) -> Scan<'_> {
        Scan::empty(&self.rows, self.first_order())
    }

    /// The subjects of the quads that match a pattern, each once.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, TermId, vocab};
    ///
    /// fn instances(dataset: &Dataset, class: TermId) -> Vec<TermId> {
    ///     dataset
    ///         .subjects(Pattern::ANY.predicate(vocab::rdf::TYPE).object(class))
    ///         .collect()
    /// }
    /// ```
    #[must_use]
    pub fn subjects(&self, pattern: Pattern) -> Terms<'_> {
        self.terms(Position::Subject, pattern)
    }

    /// The predicates of the quads that match a pattern, each once.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, TermId};
    ///
    /// fn has_property(dataset: &Dataset, subject: TermId, property: TermId) -> bool {
    ///     let mut properties = dataset.predicates(Pattern::ANY.subject(subject));
    ///     properties.any(|found| found == property)
    /// }
    /// ```
    #[must_use]
    pub fn predicates(&self, pattern: Pattern) -> Terms<'_> {
        self.terms(Position::Predicate, pattern)
    }

    /// The objects of the quads that match a pattern, each once.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Pattern, TermId, vocab};
    ///
    /// fn first_label(dataset: &Dataset, subject: TermId) -> Option<TermId> {
    ///     let labels = Pattern::ANY.subject(subject).predicate(vocab::rdfs::LABEL);
    ///     dataset.objects(labels).next()
    /// }
    /// ```
    #[must_use]
    pub fn objects(&self, pattern: Pattern) -> Terms<'_> {
        self.terms(Position::Object, pattern)
    }

    /// Every graph, with the default graph first, as [`Document::graphs`](crate::Document::graphs) describes.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, GraphName};
    ///
    /// let dataset = Dataset::new();
    /// let names: Vec<GraphName> = dataset.graphs().map(|graph| graph.name()).collect();
    /// assert_eq!(names, [GraphName::Default]);
    /// ```
    #[must_use]
    pub fn graphs(&self) -> Graphs<'_> {
        Graphs::new(self)
    }

    /// The graph without a name, which every dataset has. It can be empty.
    ///
    /// ```
    /// use lekton_rdf::Dataset;
    ///
    /// assert!(Dataset::new().default_graph().is_empty());
    /// ```
    #[must_use]
    pub fn default_graph(&self) -> GraphView<'_> {
        GraphView::new(self, GraphName::Default)
    }

    /// The graph of this name, as [`Document::graph`](crate::Document::graph) describes. A name that no quad uses gives an empty
    /// graph.
    ///
    /// ```
    /// use lekton_rdf::{Dataset, Quad};
    ///
    /// fn size_of_graph(dataset: &Dataset, quad: Quad) -> usize {
    ///     dataset.graph(quad.graph()).len()
    /// }
    /// ```
    #[must_use]
    pub fn graph(&self, name: impl Into<GraphName>) -> GraphView<'_> {
        GraphView::new(self, name.into())
    }

    /// The terms at one position of the quads that match a pattern, each once.
    pub(crate) fn terms(&self, position: Position, pattern: Pattern) -> Terms<'_> {
        let plan = Plan::new(self.indexes, pattern, Some(position));
        let scan = Scan::new(&self.rows, plan);
        if let Some(depth) = plan.first.group_depth {
            Terms::grouped(scan, position, depth)
        } else if pattern.fixed_bits(position).is_some() {
            Terms::listed(scan.take(1), position)
        } else {
            Terms::listed(scan, position)
        }
    }
}

impl<'a> IntoIterator for &'a Dataset {
    type Item = Quad;
    type IntoIter = Scan<'a>;

    fn into_iter(self) -> Scan<'a> {
        self.iter()
    }
}
