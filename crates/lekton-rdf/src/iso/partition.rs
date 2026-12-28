//! Classes of nodes that may still be partners.

use crate::{
    Position,
    Quad,
    TermId,
    iso::{
        budget::{Budget, Unfinished},
        incidence::Incidence,
        sides::{Side, Sides},
        table::Table,
    },
};
use alloc::vec::Vec;

/// The nodes of both graphs in classes, each with as many nodes of the one as of the other.
///
/// A class is a range of places, the same in both graphs. Splitting a class gives its last places to a new one, so a split
/// is undone by giving them back.
#[derive(Debug)]
pub(super) struct Partition {
    /// The classes, a later one after the one it was split from.
    classes: Table<Class>,
    /// The nodes of each graph in their places.
    arrangements: Sides<Arrangement>,
}

/// The places of a class.
#[derive(Clone, Copy, Debug)]
pub(super) struct Class {
    /// The first place.
    start: u32,
    /// The number of places, which is never 0.
    pub(super) length: u32,
    /// The class that it was split from. A class of the start is its own.
    parent: u32,
}

/// The nodes of one graph.
#[derive(Debug)]
struct Arrangement {
    /// The node in each place.
    nodes: Table<u32>,
    /// The place of each node.
    places: Table<u32>,
    /// The class of each node.
    classes: Table<u32>,
}

/// What a statement says apart from which blank nodes it is about.
///
/// At each position it has the id of the term, or 0 for the default graph. A blank node is replaced by the first position that
/// holds the same one, counted from 1. No id is such a small number.
type Outline = [u32; 4];

impl Partition {
    /// All blank nodes in one class, and the statements in a class for each outline. `None` means that the graphs differ in
    /// the number of nodes of a class.
    pub(super) fn new(graphs: &Sides<Incidence>, statements: &Sides<Vec<Quad>>, budget: &mut Budget) -> Result<Option<Partition>, Unfinished> {
        let blank_count = graphs.first.blanks().len();
        let node_count = graphs.first.node_count()?;
        if blank_count != graphs.second.blanks().len() || node_count != graphs.second.node_count()? {
            return Ok(None);
        }
        let blank_count = u32::try_from(blank_count).map_err(|_| Unfinished)?;
        // The statements of each graph are sorted by their outlines, and then every node gets its place.
        budget.spend(statements.first.len() + statements.second.len())?;
        budget.spend(node_count as usize)?;
        budget.spend(node_count as usize)?;
        let outlines = Sides {
            first: outlines(blank_count, &statements.first),
            second: outlines(blank_count, &statements.second),
        };
        let sequence = |outlines: &[(Outline, u32)]| outlines.iter().map(|(outline, _)| *outline).collect::<Vec<Outline>>();
        let kinds = sequence(&outlines.first);
        if kinds != sequence(&outlines.second) {
            return Ok(None);
        }
        let classes = first_classes(blank_count, &kinds)?;
        let arrangements = outlines.try_map(|outlines| {
            let nodes = (0..blank_count).chain(outlines.iter().map(|(_, node)| *node)).collect();
            Arrangement::new(nodes, node_count, &classes)
        })?;
        Ok(Some(Partition { classes, arrangements }))
    }

    /// The number of classes, which is the number of the next one.
    pub(super) fn count(&self) -> Result<u32, Unfinished> {
        self.classes.len()
    }

    /// The class of this number.
    pub(super) fn class(&self, class: u32) -> Result<Class, Unfinished> {
        self.classes.get(class)
    }

    /// The number of the class that a node is in.
    pub(super) fn class_of(&self, side: Side, node: u32) -> Result<u32, Unfinished> {
        self.arrangements.of(side).classes.get(node)
    }

    /// The nodes of a class, in no particular order.
    pub(super) fn nodes(&self, side: Side, class: u32) -> Result<&[u32], Unfinished> {
        let Class { start, length, .. } = self.classes.get(class)?;
        self.arrangements.of(side).nodes.range(start, start + length)
    }

    /// The node of the second graph that shares its class with this one of the first graph and with no other, or `None` if
    /// there are others.
    pub(super) fn only_partner(&self, node: u32) -> Result<Option<u32>, Unfinished> {
        let class = self.class_of(Side::First, node)?;
        match self.nodes(Side::Second, class)? {
            [partner] => Ok(Some(*partner)),
            _others => Ok(None),
        }
    }

    /// Whether every class has one node of each graph.
    pub(super) fn is_discrete(&self) -> Result<bool, Unfinished> {
        Ok(self.classes.len()? == self.arrangements.first.nodes.len()?)
    }

    /// Splits nodes of a class off into a new one and returns its number. There are as many from each graph, and fewer than
    /// the class has.
    pub(super) fn split(&mut self, class: u32, first: impl ExactSizeIterator<Item = u32>, second: impl Iterator<Item = u32>) -> Result<u32, Unfinished> {
        let added = self.classes.len()?;
        let length = u32::try_from(first.len()).map_err(|_| Unfinished)?;
        let rest = self.classes.get_mut(class)?;
        rest.length = rest.length.checked_sub(length).ok_or(Unfinished)?;
        let start = rest.start + rest.length;
        self.classes.push(Class { start, length, parent: class });
        self.arrangements.first.move_to(start, added, first)?;
        self.arrangements.second.move_to(start, added, second)?;
        Ok(added)
    }

    /// Undoes every split since there were `count` classes, in one step for each node that changes its class.
    pub(super) fn undo(&mut self, count: u32, budget: &mut Budget) -> Result<(), Unfinished> {
        while self.classes.len()? > count {
            let Class { start, length, parent } = self.classes.pop()?;
            budget.spend(length as usize)?;
            for side in Side::BOTH {
                self.arrangements.of_mut(side).give_back(start, length, parent)?;
            }
            self.classes.get_mut(parent)?.length += length;
        }
        Ok(())
    }
}

impl Arrangement {
    /// The nodes in the given order, where the classes take the places in turn.
    fn new(nodes: Vec<u32>, node_count: u32, classes: &Table<Class>) -> Result<Arrangement, Unfinished> {
        let mut arrangement = Arrangement {
            nodes: Table::from(nodes),
            places: Table::filled(0, node_count),
            classes: Table::filled(0, node_count),
        };
        for number in 0..classes.len()? {
            let Class { start, length, .. } = classes.get(number)?;
            for place in start..start + length {
                let node = arrangement.nodes.get(place)?;
                *arrangement.places.get_mut(node)? = place;
                *arrangement.classes.get_mut(node)? = number;
            }
        }
        Ok(arrangement)
    }

    /// Puts nodes into the places from `start` on and into a class. The nodes that were there take their places in exchange.
    fn move_to(&mut self, start: u32, class: u32, nodes: impl Iterator<Item = u32>) -> Result<(), Unfinished> {
        for (place, node) in (start..).zip(nodes) {
            let old_place = self.places.get(node)?;
            let other = self.nodes.get(place)?;
            *self.nodes.get_mut(old_place)? = other;
            *self.places.get_mut(other)? = old_place;
            *self.nodes.get_mut(place)? = node;
            *self.places.get_mut(node)? = place;
            *self.classes.get_mut(node)? = class;
        }
        Ok(())
    }

    /// Puts the nodes in a range of places back into a class.
    fn give_back(&mut self, start: u32, length: u32, class: u32) -> Result<(), Unfinished> {
        for node in self.nodes.range(start, start + length)? {
            *self.classes.get_mut(*node)? = class;
        }
        Ok(())
    }
}

/// The class of the blank nodes and one for each run of equal outlines.
fn first_classes(blank_count: u32, kinds: &[Outline]) -> Result<Table<Class>, Unfinished> {
    let statement_classes = kinds
        .chunk_by(|one, next| one == next)
        .map(|run| u32::try_from(run.len()).map_err(|_| Unfinished));
    let mut classes = Table::from(Vec::new());
    let mut start = 0;
    for length in [Ok(blank_count)].into_iter().chain(statement_classes) {
        let length = length?;
        let parent = classes.len()?;
        classes.push(Class { start, length, parent });
        start += length;
    }
    Ok(classes)
}

/// The outline of each statement with its number as a node, equal ones side by side.
fn outlines(blank_count: u32, statements: &[Quad]) -> Vec<(Outline, u32)> {
    let mut outlines: Vec<(Outline, u32)> = statements.iter().map(|quad| outline(*quad)).zip(blank_count..).collect();
    outlines.sort_unstable();
    outlines
}

/// The outline of a statement.
fn outline(quad: Quad) -> Outline {
    let terms = [Position::Subject, Position::Predicate, Position::Object, Position::Graph].map(|position| quad.term(position));
    terms.map(|term| match term {
        Some(blank) if blank.is_blank() => {
            let first = terms.into_iter().zip(1..).find(|(other, _)| *other == term);
            first.map_or(0, |(_, position)| position)
        }
        Some(other) => TermId::to_bits(other),
        None => 0,
    })
}
