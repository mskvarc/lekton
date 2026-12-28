//! Which quads a pattern selects.

use crate::{GraphName, GraphSlot, Pattern, Position, Quad, Slot};

impl Pattern {
    /// Whether a quad matches the pattern. A [`Triple`](crate::Triple) is matched as a statement of the default graph.
    ///
    /// ```
    /// use lekton_rdf::{GraphName, Pattern, Quad, vocab};
    ///
    /// let quad = Quad::new(
    ///     vocab::rdfs::LABEL,
    ///     vocab::rdf::TYPE,
    ///     vocab::rdf::PROPERTY,
    ///     GraphName::Default,
    /// )?;
    /// assert!(Pattern::ANY.predicate(vocab::rdf::TYPE).matches(quad));
    /// assert!(!Pattern::ANY.predicate(vocab::rdfs::LABEL).matches(quad));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[must_use]
    pub fn matches(self, statement: impl Into<Quad>) -> bool {
        let quad = statement.into();
        self.subject.accepts(quad.subject())
            && self.predicate.accepts(quad.predicate())
            && self.object.accepts(quad.object())
            && self.graph.accepts(quad.graph())
            && self.variables_agree(quad)
    }

    /// The bits that a quad has to have at this position, or `None` if the pattern does not ask for one term there. The
    /// default graph is 0.
    pub(crate) const fn fixed_bits(self, position: Position) -> Option<u32> {
        let slot = match position {
            Position::Subject => self.subject,
            Position::Predicate => self.predicate,
            Position::Object => self.object,
            Position::Graph => {
                return match self.graph {
                    GraphSlot::Default => Some(0),
                    GraphSlot::Is(name) => Some(name.to_bits()),
                    GraphSlot::Any | GraphSlot::AnyNamed | GraphSlot::Var(_) => None,
                };
            }
        };
        match slot {
            Slot::Is(term) => Some(term.to_bits()),
            Slot::Any | Slot::Var(_) => None,
        }
    }

    /// Whether no quad of the default graph can match, although the pattern does not fix one named graph.
    pub(crate) fn excludes_default_graph(self) -> bool {
        match self.graph {
            GraphSlot::AnyNamed => true,
            // The default graph has no name that could stand in another position too.
            GraphSlot::Var(variable) => self.shares_graph_variable(variable),
            GraphSlot::Any | GraphSlot::Default | GraphSlot::Is(_) => false,
        }
    }

    /// Whether the graph alone never keeps a quad from matching.
    pub(crate) fn takes_every_graph(self) -> bool {
        match self.graph {
            GraphSlot::Any => true,
            GraphSlot::Var(variable) => !self.shares_graph_variable(variable),
            GraphSlot::Default | GraphSlot::AnyNamed | GraphSlot::Is(_) => false,
        }
    }

    /// Whether the variable of the graph stands in another position too.
    fn shares_graph_variable(self, variable: u8) -> bool {
        [self.subject, self.predicate, self.object].contains(&Slot::Var(variable))
    }

    /// Whether two positions have to hold the same term.
    pub(crate) fn repeats_a_variable(self) -> bool {
        self.repeated_variables().next().is_some()
    }

    /// The pattern that a quad of one graph has to match. The result fixes the graph. If no quad of the graph can match, there
    /// is none.
    pub(crate) fn within_graph(self, name: GraphName) -> Option<Pattern> {
        let graph = GraphSlot::from(name);
        let fits = match self.graph {
            GraphSlot::Any => true,
            GraphSlot::AnyNamed => name != GraphName::Default,
            GraphSlot::Default | GraphSlot::Is(_) => self.graph == graph,
            GraphSlot::Var(variable) => return self.with_graph_variable(variable, name),
        };
        fits.then_some(Pattern { graph, ..self })
    }

    /// The pattern with the graph and every position that shares its variable set to the name of the graph.
    fn with_graph_variable(self, variable: u8, name: GraphName) -> Option<Pattern> {
        let GraphName::Named(name) = name else {
            // A shared variable stands for a term, and the default graph has none.
            return (!self.shares_graph_variable(variable)).then_some(self.default_graph());
        };
        let set = |slot: Slot| if slot == Slot::Var(variable) { Slot::Is(name) } else { slot };
        Some(Pattern {
            subject: set(self.subject),
            predicate: set(self.predicate),
            object: set(self.object),
            graph: GraphSlot::Is(name),
        })
    }

    /// Whether every two positions with the same variable hold the same term.
    fn variables_agree(self, quad: Quad) -> bool {
        let terms = [Some(quad.subject()), Some(quad.predicate()), Some(quad.object()), quad.graph().term()];
        self.repeated_variables().all(|(first, second)| terms.get(first) == terms.get(second))
    }

    /// Every pair of positions with the same variable, as places in the order subject, predicate, object and graph. The graph
    /// is never the first of a pair.
    fn repeated_variables(self) -> impl Iterator<Item = (usize, usize)> {
        let graph = match self.graph {
            GraphSlot::Var(variable) => Some(variable),
            GraphSlot::Any | GraphSlot::Default | GraphSlot::AnyNamed | GraphSlot::Is(_) => None,
        };
        let [subject, predicate, object] = [self.subject, self.predicate, self.object].map(Slot::variable);
        let same = |first: Option<u8>, second: Option<u8>| first.is_some() && first == second;
        [
            ((0, 1), same(subject, predicate)),
            ((0, 2), same(subject, object)),
            ((0, 3), same(subject, graph)),
            ((1, 2), same(predicate, object)),
            ((1, 3), same(predicate, graph)),
            ((2, 3), same(object, graph)),
        ]
        .into_iter()
        .filter_map(|(pair, is_repeated)| is_repeated.then_some(pair))
    }
}
