//! The search for a mapping where equal surroundings do not decide.

use crate::iso::{
    budget::{Budget, Unfinished},
    components::{Components, Group, Span},
    incidence::Incidence,
    matching::{Matching, Task, Verdict},
    partition::Partition,
    partners::Partners,
    refinement::{Refined, Refinement},
    sides::{Side, Sides},
};
use alloc::vec::Vec;

/// Finds a partner for every blank node.
///
/// The classes are stable whenever [`Components`] are looked for, which means that the nodes of a class have equally many
/// edges to each class. A mapping that keeps to stable classes is an isomorphism as soon as it is one on each component,
/// because statements in full classes are mapped to statements by every such mapping, and all others hold open nodes of one
/// component only. So the components are compared two at a time, and the following is why that loses no mapping.
///
/// - An isomorphism that keeps to the classes maps full classes to full classes and links to links, so it maps each
///   component to a whole component with as many nodes of each class, which is one of the same [`Group`]. The graphs
///   are therefore isomorphic exactly if each component can get an isomorphic one for itself. Being isomorphic is
///   transitive, so any choice among the isomorphic ones will do, and it is never taken back.
/// - Within two components, one node of the first is paired with each node of its class in the second in turn. An isomorphism
///   maps the node to one of them, so if no pair leads to a mapping, there is none.
/// - A pair gets a class of its own, and this splits other classes. It never splits the nodes outside the two components
///   from each other. No link joins them to a node of the two, so only statements in full classes do, and through these
///   all outer nodes of a class meet each class that splits it equally often. Both graphs have equally many of them, because
///   the two components have equally many nodes of each class. So a difference between the graphs is one between the two
///   components, also if the graphs are not isomorphic.
/// - An isomorphism between the two components that contains the pair keeps to the new classes too, for the reason that
///   [`Refinement`] gives.
/// - The new classes of the two components hold no node of another component. Such a node would be linked to one that shares a
///   class with a neighbour, and so on up to the pair, which is alone in its class. So two components are compared
///   without a look at the others, and what is left of them falls into components of its own.
///
/// The components that are left after a pair are compared in the same way, one level deeper. The levels are kept in a list and
/// not on the stack of the program, because their number can grow with the input. Each pair decides at least one node and
/// each level has a fixed number of pairs to try, so the search ends. When the comparison of two components ends, the
/// classes are again what they were before it.
pub(super) struct Search<'a> {
    /// The graphs.
    graphs: &'a Sides<Incidence>,
    /// The classes.
    partition: Partition,
    /// What splits them.
    refinement: Refinement,
    /// The components of the open nodes.
    components: Components,
    /// The mapping.
    partners: Partners,
    /// The comparisons that are not finished, each a part of the one before it. The first one is that of the graphs.
    levels: Vec<Level>,
}

/// Two components that are being compared, or the two graphs.
struct Level {
    /// Their nodes.
    span: Span,
    /// The pair that is being tried, or `None` for the graphs.
    trial: Option<Trial>,
    /// The groups of the components that are left and were not looked at yet.
    groups: Vec<Group>,
    /// The group that is being looked at.
    matching: Option<Matching>,
}

/// What a comparison needs next.
enum Step {
    /// The verdict on two components of what it left open.
    Compare(Span),
    /// Nothing, because the pair that it tries has this verdict.
    Finished(Verdict),
}

/// A node of the first graph that is paired with the nodes of its class in turn.
#[derive(Clone, Copy)]
struct Trial {
    /// The number of classes before the pair.
    class_count: u32,
    /// The class of the node before the pair.
    class: u32,
    /// The node of the first graph.
    node: u32,
    /// The last partner that was tried. They come in the order of their numbers.
    partner: Option<u32>,
}

impl<'a> Search<'a> {
    /// A search in graphs whose nodes are in these classes.
    pub(super) fn new(graphs: &'a Sides<Incidence>, partition: Partition, budget: &mut Budget) -> Result<Search<'a>, Unfinished> {
        let node_count = graphs.first.node_count()?;
        let blank_count = u32::try_from(graphs.first.blanks().len()).map_err(|_| Unfinished)?;
        // Every node gets its entries in the tables.
        budget.spend(node_count as usize)?;
        let mut refinement = Refinement::new(node_count);
        // The first class holds the blank nodes. The statements of another class have equally many, so it splits nothing.
        for class in 1..partition.count()? {
            refinement.enqueue(class)?;
        }
        Ok(Search {
            graphs,
            partition,
            refinement,
            components: Components::new(blank_count),
            partners: Partners::new(blank_count),
            levels: Vec::new(),
        })
    }

    /// The mapping, or `None` if no isomorphism keeps to the classes.
    pub(super) fn run(mut self, budget: &mut Budget) -> Result<Option<Partners>, Unfinished> {
        if self.refinement.run(&mut self.partition, self.graphs, budget)? == Refined::Different {
            return Ok(None);
        }
        let all = Span {
            starts: Sides::default(),
            length: u32::try_from(self.graphs.first.blanks().len()).map_err(|_| Unfinished)?,
        };
        let groups = if self.partition.is_discrete()? {
            Some(Vec::new())
        } else {
            self.components.split(all, &self.partition, self.graphs, budget)?
        };
        let Some(groups) = groups else {
            return Ok(None);
        };
        self.levels.push(Level {
            span: all,
            trial: None,
            groups,
            matching: None,
        });
        loop {
            match self.next_step(budget)? {
                Step::Compare(span) => {
                    if self.begin(span, budget)? == Verdict::Different {
                        self.end(Verdict::Different, budget)?;
                    }
                }
                Step::Finished(verdict) if self.levels.len() > 1 => {
                    if verdict == Verdict::Same {
                        self.keep_partners(budget)?;
                        self.end(Verdict::Same, budget)?;
                    } else if self.try_partners(budget)? == Verdict::Different {
                        self.end(Verdict::Different, budget)?;
                    }
                }
                Step::Finished(Verdict::Same) => {
                    self.keep_partners(budget)?;
                    return Ok(Some(self.partners));
                }
                Step::Finished(Verdict::Different) => return Ok(None),
            }
        }
    }

    /// What the innermost comparison needs next.
    fn next_step(&mut self, budget: &mut Budget) -> Result<Step, Unfinished> {
        let level = self.levels.last_mut().ok_or(Unfinished)?;
        loop {
            budget.spend(1)?;
            match level.matching.as_ref().map(Matching::task) {
                Some(Task::Compare(span)) => return Ok(Step::Compare(span)),
                Some(Task::Finished(Verdict::Different)) => return Ok(Step::Finished(Verdict::Different)),
                Some(Task::Finished(Verdict::Same)) => level.matching = None,
                None => match level.groups.pop() {
                    Some(group) if group.is_of_single_nodes() => self.partners.set_by_place(group.span(), &self.components, budget)?,
                    Some(group) => level.matching = Some(Matching::new(group, budget)?),
                    None => return Ok(Step::Finished(Verdict::Same)),
                },
            }
        }
    }

    /// Begins to compare two components with the first pair that tells nothing against them, or finds that no pair does.
    fn begin(&mut self, span: Span, budget: &mut Budget) -> Result<Verdict, Unfinished> {
        let (class, node) = self.choose_node(span, budget)?;
        self.levels.push(Level {
            span,
            trial: Some(Trial {
                class_count: self.partition.count()?,
                class,
                node,
                partner: None,
            }),
            groups: Vec::new(),
            matching: None,
        });
        self.try_partners(budget)
    }

    /// Ends the innermost comparison with a verdict, and tells the one around it.
    fn end(&mut self, verdict: Verdict, budget: &mut Budget) -> Result<(), Unfinished> {
        let level = self.levels.pop().ok_or(Unfinished)?;
        let trial = level.trial.ok_or(Unfinished)?;
        self.partition.undo(trial.class_count, budget)?;
        let around = self.levels.last_mut().ok_or(Unfinished)?;
        around.matching.as_mut().ok_or(Unfinished)?.record(verdict);
        Ok(())
    }

    /// Keeps the partners of the nodes of the innermost comparison that its classes decide.
    fn keep_partners(&mut self, budget: &mut Budget) -> Result<(), Unfinished> {
        let level = self.levels.last().ok_or(Unfinished)?;
        self.partners.set_by_class(level.span, &self.components, &self.partition, budget)
    }

    /// The node to pair of the component of the first graph in a span, with its class.
    ///
    /// It is of a class with as many nodes of the component as possible, because those are the least determined and a pair of
    /// them tells the most others apart.
    fn choose_node(&self, span: Span, budget: &mut Budget) -> Result<(u32, u32), Unfinished> {
        budget.spend(span.length as usize)?;
        let nodes = self.components.nodes(Side::First, span)?.iter();
        let with_class = nodes.map(|node| Ok((self.partition.class_of(Side::First, *node)?, *node)));
        let mut by_class = with_class.collect::<Result<Vec<(u32, u32)>, Unfinished>>()?;
        by_class.sort_unstable();
        let classes = by_class.chunk_by(|(one, _), (next, _)| one == next);
        // Of equally large classes this is the one that was split off first. A later one can lie far from the nodes that were
        // told apart so far, and a wrong pair there shows only after many others were tried.
        classes.rev().max_by_key(|nodes| nodes.len()).and_then(<[_]>::first).copied().ok_or(Unfinished)
    }

    /// The next partner to try, which is a node of the class in the component of the second graph in a span, or `None` after the
    /// last one.
    fn next_partner(&self, span: Span, trial: Trial, budget: &mut Budget) -> Result<Option<u32>, Unfinished> {
        budget.spend(span.length as usize)?;
        let mut next = None;
        for node in self.components.nodes(Side::Second, span)? {
            let is_untried = Some(*node) > trial.partner && self.partition.class_of(Side::Second, *node)? == trial.class;
            if is_untried && next.is_none_or(|next| *node < next) {
                next = Some(*node);
            }
        }
        Ok(next)
    }

    /// Tries the partners that are left for the innermost pair until one tells nothing against its components.
    fn try_partners(&mut self, budget: &mut Budget) -> Result<Verdict, Unfinished> {
        loop {
            let level = self.levels.last().ok_or(Unfinished)?;
            let (span, trial) = (level.span, level.trial.ok_or(Unfinished)?);
            self.partition.undo(trial.class_count, budget)?;
            let Some(partner) = self.next_partner(span, trial, budget)? else {
                return Ok(Verdict::Different);
            };
            let level = self.levels.last_mut().ok_or(Unfinished)?;
            level.trial = Some(Trial {
                partner: Some(partner),
                ..trial
            });
            if self.pair(trial.class, trial.node, partner, budget)? == Verdict::Same {
                return Ok(Verdict::Same);
            }
        }
    }

    /// Puts a node of each graph into a class of their own and splits what this tells apart. What is left of the innermost
    /// comparison then falls into components.
    fn pair(&mut self, class: u32, first: u32, second: u32, budget: &mut Budget) -> Result<Verdict, Unfinished> {
        let pair = self.partition.split(class, [first].into_iter(), [second].into_iter())?;
        self.refinement.enqueue(pair)?;
        if self.refinement.run(&mut self.partition, self.graphs, budget)? == Refined::Different {
            return Ok(Verdict::Different);
        }
        let level = self.levels.last_mut().ok_or(Unfinished)?;
        level.matching = None;
        match self.components.split(level.span, &self.partition, self.graphs, budget)? {
            Some(groups) => {
                level.groups = groups;
                Ok(Verdict::Same)
            }
            None => Ok(Verdict::Different),
        }
    }
}
