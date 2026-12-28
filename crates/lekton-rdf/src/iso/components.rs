//! Blank nodes that have to be decided together.

use crate::iso::{
    budget::{Budget, Unfinished},
    incidence::{Edge, Incidence},
    partition::Partition,
    sides::{Side, Sides},
    table::Table,
};
use alloc::vec::Vec;
use core::ops::Range;

/// The blank nodes of both graphs, in an order that puts those of one component side by side.
///
/// A blank node is open while its class has more than one node of its graph. A statement links the open nodes that it holds,
/// unless its class is full. A class of statements is full if it has a statement for every choice of different nodes from
/// the classes of its blank nodes. Every mapping that keeps to the classes maps a full class to itself, so such a statement
/// does not make its nodes depend on each other. Nodes that are linked, directly or through others, are a component.
#[derive(Debug)]
pub(super) struct Components {
    /// The blank nodes of each graph. A component that falls apart has its parts in the places that it had.
    members: Sides<Table<u32>>,
    /// Marks the nodes that were found, which are none between two calls.
    is_found: Table<bool>,
}

/// As many blank nodes of the one graph as of the other, side by side in [`Components`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Span {
    /// The place of the first one in each graph.
    pub(super) starts: Sides<u32>,
    /// Their number in each graph.
    pub(super) length: u32,
}

/// Components with the same number of nodes of each class. Only two of one group can be isomorphic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Group {
    /// The nodes of all of them.
    span: Span,
    /// The number of nodes that each has.
    size: u32,
}

/// The components of one graph in a range of places.
#[derive(PartialEq, Eq, Debug)]
struct Outline {
    /// The number of nodes of each component.
    sizes: Vec<u32>,
    /// The classes of these nodes, ascending within each component.
    classes: Vec<u32>,
}

/// What links the open nodes of one graph.
struct Links<'a> {
    /// Which of the two graphs it is.
    side: Side,
    /// The graph.
    graph: &'a Incidence,
    /// The classes.
    partition: &'a Partition,
}

impl Span {
    /// The places in one graph.
    const fn places(self, side: Side) -> (u32, u32) {
        let start = *self.starts.of(side);
        (start, start + self.length)
    }
}

impl Group {
    /// The components of so many nodes each that fill a span.
    pub(super) const fn new(span: Span, size: u32) -> Group {
        Group { span, size }
    }

    /// The number of components that each graph has.
    pub(super) const fn count(self) -> u32 {
        // A component has at least one node.
        match self.span.length.checked_div(self.size) {
            Some(count) => count,
            None => 0,
        }
    }

    /// Whether each component is a single node.
    pub(super) const fn is_of_single_nodes(self) -> bool {
        self.size == 1
    }

    /// The nodes of all components.
    pub(super) const fn span(self) -> Span {
        self.span
    }

    /// The nodes of one component of each graph, given by its number in the group.
    pub(super) const fn pair(self, first: u32, second: u32) -> Span {
        Span {
            starts: Sides {
                first: self.span.starts.first + first * self.size,
                second: self.span.starts.second + second * self.size,
            },
            length: self.size,
        }
    }
}

impl Components {
    /// The blank nodes of graphs that have so many each, in the order of their numbers.
    pub(super) fn new(blank_count: u32) -> Components {
        let members = || Table::from((0..blank_count).collect::<Vec<u32>>());
        Components {
            members: Sides {
                first: members(),
                second: members(),
            },
            is_found: Table::filled(false, blank_count),
        }
    }

    /// The nodes of a span in one graph.
    pub(super) fn nodes(&self, side: Side, span: Span) -> Result<&[u32], Unfinished> {
        let (start, end) = span.places(side);
        self.members.of(side).range(start, end)
    }

    /// Finds the components of the open nodes in a span, in groups, or `None` if the graphs differ in them.
    ///
    /// The nodes of the span change their places, so that each group is a span. Nodes that are not open come last. The group
    /// with the smallest components is the last one in the list.
    pub(super) fn split(
        &mut self,
        span: Span,
        partition: &Partition,
        graphs: &Sides<Incidence>,
        budget: &mut Budget,
    ) -> Result<Option<Vec<Group>>, Unfinished> {
        let links = |side| Links {
            side,
            graph: graphs.of(side),
            partition,
        };
        let first = self.arrange(span, &links(Side::First), budget)?;
        let second = self.arrange(span, &links(Side::Second), budget)?;
        Ok(if first == second { Some(groups(span, &first)?) } else { None })
    }

    /// Puts the components in a span of one graph side by side, those with equal classes next to each other.
    fn arrange(&mut self, span: Span, links: &Links<'_>, budget: &mut Budget) -> Result<Outline, Unfinished> {
        budget.spend(span.length as usize)?;
        let (start, end) = span.places(links.side);
        let mut found = Vec::new();
        let mut closed = Vec::new();
        let mut components: Vec<Range<usize>> = Vec::new();
        for node in self.members.of(links.side).range(start, end)? {
            if !links.is_open(*node)? {
                closed.push(*node);
            } else if !self.is_found.get(*node)? {
                let component = found.len();
                links.follow(*node, &mut found, &mut self.is_found, budget)?;
                components.push(component..found.len());
            }
        }
        // Sorting the nodes and the components takes as many steps as there are nodes.
        budget.spend(found.len())?;
        for component in &components {
            found.get_mut(component.clone()).ok_or(Unfinished)?.sort_unstable();
        }
        let nodes = |component: &Range<usize>| found.get(component.clone()).ok_or(Unfinished);
        components.sort_unstable_by(|one, other| {
            // Each component is read again below, where one that is not there is an error.
            let classes = |component| nodes(component).into_iter().flatten().map(|(class, _)| *class);
            one.len().cmp(&other.len()).then_with(|| classes(one).cmp(classes(other)))
        });
        let mut outline = Outline {
            sizes: Vec::with_capacity(components.len()),
            classes: Vec::with_capacity(found.len()),
        };
        let mut place = start;
        let members = self.members.of_mut(links.side);
        for component in &components {
            outline.sizes.push(u32::try_from(component.len()).map_err(|_| Unfinished)?);
            for (class, node) in nodes(component)? {
                outline.classes.push(*class);
                *members.get_mut(place)? = *node;
                *self.is_found.get_mut(*node)? = false;
                place += 1;
            }
        }
        for node in closed {
            *members.get_mut(place)? = node;
            place += 1;
        }
        Ok(outline)
    }
}

impl Links<'_> {
    /// Whether a blank node is open.
    fn is_open(&self, blank: u32) -> Result<bool, Unfinished> {
        Ok(self.partition.class(self.class_of(blank)?)?.length > 1)
    }

    /// The class of a node.
    fn class_of(&self, node: u32) -> Result<u32, Unfinished> {
        self.partition.class_of(self.side, node)
    }

    /// Adds an open node and all that are linked to it to the nodes that were found, each with its class.
    fn follow(&self, node: u32, found: &mut Vec<(u32, u32)>, is_found: &mut Table<bool>, budget: &mut Budget) -> Result<(), Unfinished> {
        let mut done = found.len();
        *is_found.get_mut(node)? = true;
        found.push((self.class_of(node)?, node));
        while let Some((_, node)) = found.get(done).copied() {
            done += 1;
            for statement in self.graph.edges(node)? {
                let others = self.graph.edges(statement.node)?;
                budget.spend(others.len())?;
                if self.is_in_full_class(statement.node, others)? {
                    continue;
                }
                for other in others {
                    if !is_found.get(other.node)? && self.is_open(other.node)? {
                        *is_found.get_mut(other.node)? = true;
                        found.push((self.class_of(other.node)?, other.node));
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether the class of a statement has one for every choice of different nodes from the classes of its blank nodes.
    ///
    /// No two statements of a class hold the same nodes at the same positions, because they agree in everything else. So it
    /// is enough to count them.
    fn is_in_full_class(&self, statement: u32, edges: &[Edge]) -> Result<bool, Unfinished> {
        let is_first_use = |place: usize, edge: &Edge| edges.iter().take(place).all(|earlier| earlier.node != edge.node);
        let mut choices: u128 = 1;
        for (place, edge) in edges.iter().enumerate().filter(|(place, edge)| is_first_use(*place, edge)) {
            let class = self.class_of(edge.node)?;
            let mut left = self.partition.class(class)?.length;
            // A node that another position took from the same class cannot be chosen again.
            for (_, other) in edges.iter().take(place).enumerate().filter(|(place, edge)| is_first_use(*place, edge)) {
                if self.class_of(other.node)? == class {
                    left = left.checked_sub(1).ok_or(Unfinished)?;
                }
            }
            choices = choices.saturating_mul(u128::from(left));
        }
        Ok(u128::from(self.partition.class(self.class_of(statement)?)?.length) == choices)
    }
}

/// The groups of components that begin where the span does.
fn groups(span: Span, outline: &Outline) -> Result<Vec<Group>, Unfinished> {
    let mut groups: Vec<Group> = Vec::new();
    let mut place = 0;
    let mut last: Option<&[u32]> = None;
    for size in &outline.sizes {
        let end = place + *size as usize;
        let classes = outline.classes.get(place..end).ok_or(Unfinished)?;
        match groups.last_mut() {
            Some(group) if last == Some(classes) => group.span.length += size,
            Some(_) | None => {
                let offset = u32::try_from(place).map_err(|_| Unfinished)?;
                let starts = Sides {
                    first: span.starts.first + offset,
                    second: span.starts.second + offset,
                };
                groups.push(Group::new(Span { starts, length: *size }, *size));
            }
        }
        last = Some(classes);
        place = end;
    }
    groups.reverse();
    Ok(groups)
}
