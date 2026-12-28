//! Splitting classes until the nodes of each have equal surroundings.

use crate::{
    Position,
    iso::{
        budget::{Budget, Unfinished},
        incidence::Incidence,
        partition::Partition,
        sides::{Side, Sides},
        table::Table,
    },
};
use alloc::vec::Vec;
use core::{mem, ops::Range};

/// What refining a partition led to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Refined {
    /// The nodes of a class have equally many edges to each class, at each position. That holds in both graphs.
    Stable,
    /// The graphs differ in the surroundings of a class, so no mapping that keeps to the classes is an isomorphism.
    Different,
}

/// Splits the classes of a [`Partition`] by the number of edges to other classes.
///
/// An isomorphism that maps each node to one of its class still does after a split, because it maps the edges too.
#[derive(Debug)]
pub(super) struct Refinement {
    /// The classes whose edges have to be counted.
    queue: Vec<u32>,
    /// Whether each class is in the queue. There are never more classes than nodes.
    is_queued: Table<bool>,
    /// The edges that were counted at each node, which are none between two counts.
    tallies: Sides<Table<Tally>>,
    /// The nodes at which edges were counted.
    touched: Sides<Vec<Touched>>,
}

/// The number of edges at each position, with 32 bits for each. A node has fewer edges than that.
type Tally = u128;

/// A node with edges to the class in question.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Touched {
    /// The class that the node is in.
    class: u32,
    /// Its edges.
    tally: Tally,
    /// The node.
    node: u32,
}

impl Refinement {
    /// Nothing to count yet in graphs of so many nodes.
    pub(super) fn new(node_count: u32) -> Refinement {
        Refinement {
            queue: Vec::new(),
            is_queued: Table::filled(false, node_count),
            tallies: Sides {
                first: Table::filled(0, node_count),
                second: Table::filled(0, node_count),
            },
            touched: Sides::default(),
        }
    }

    /// Asks for the edges of a class to be counted.
    pub(super) fn enqueue(&mut self, class: u32) -> Result<(), Unfinished> {
        if !mem::replace(self.is_queued.get_mut(class)?, true) {
            self.queue.push(class);
        }
        Ok(())
    }

    /// Splits classes until the queue is empty or the graphs differ. The queue is empty afterwards.
    ///
    /// Each split adds a class, and there are never more classes than nodes, so this comes to an end.
    pub(super) fn run(&mut self, partition: &mut Partition, graphs: &Sides<Incidence>, budget: &mut Budget) -> Result<Refined, Unfinished> {
        while let Some(class) = self.queue.pop() {
            *self.is_queued.get_mut(class)? = false;
            for side in Side::BOTH {
                self.count_edges(side, class, partition, graphs.of(side), budget)?;
            }
            let shape = |touched: &Touched| (touched.class, touched.tally);
            if !self.touched.first.iter().map(shape).eq(self.touched.second.iter().map(shape)) {
                self.clear_queue()?;
                return Ok(Refined::Different);
            }
            self.split_touched(partition)?;
        }
        Ok(Refined::Stable)
    }

    /// Collects the nodes with edges to a class, sorted by their class and the number of these edges.
    fn count_edges(&mut self, side: Side, class: u32, partition: &Partition, graph: &Incidence, budget: &mut Budget) -> Result<(), Unfinished> {
        let tallies = self.tallies.of_mut(side);
        let touched = self.touched.of_mut(side);
        touched.clear();
        for node in partition.nodes(side, class)? {
            let edges = graph.edges(*node)?;
            budget.spend(edges.len())?;
            for edge in edges {
                let tally = tallies.get_mut(edge.node)?;
                if *tally == 0 {
                    touched.push(Touched {
                        class: partition.class_of(side, edge.node)?,
                        tally: 0,
                        node: edge.node,
                    });
                }
                *tally += one_edge(edge.position);
            }
        }
        // Each node is sorted here, and moved if its class is split.
        budget.spend(touched.len())?;
        for entry in touched.iter_mut() {
            entry.tally = mem::take(tallies.get_mut(entry.node)?);
        }
        touched.sort_unstable();
        Ok(())
    }

    /// Splits each class by the number of edges that were counted at its nodes.
    fn split_touched(&mut self, partition: &mut Partition) -> Result<(), Unfinished> {
        // Both lists have the same classes and tallies in the same order, so their runs correspond.
        let touched = mem::take(&mut self.touched);
        let same_class = |one: &Touched, next: &Touched| one.class == next.class;
        for (first, second) in touched.first.chunk_by(same_class).zip(touched.second.chunk_by(same_class)) {
            self.split_class(partition, first, second)?;
        }
        self.touched = touched;
        Ok(())
    }

    /// Splits one class, whose nodes with edges are given.
    fn split_class(&mut self, partition: &mut Partition, first: &[Touched], second: &[Touched]) -> Result<(), Unfinished> {
        let Some(class) = first.first().map(|touched| touched.class) else {
            return Ok(());
        };
        let length = partition.class(class)?.length as usize;
        if length == 1 {
            return Ok(());
        }
        let same_tally = |one: &Touched, next: &Touched| one.tally == next.tally;
        // A class of which every node has edges keeps the largest group, and any other class keeps the nodes without edges.
        let kept = if first.len() == length {
            let sizes = first.chunk_by(same_tally).map(<[Touched]>::len).enumerate();
            sizes.max_by_key(|(_, size)| *size).map(|(group, _)| group)
        } else {
            None
        };
        let next = partition.count()?;
        for (group, (first, second)) in first.chunk_by(same_tally).zip(second.chunk_by(same_tally)).enumerate() {
            if Some(group) != kept {
                partition.split(class, first.iter().map(|touched| touched.node), second.iter().map(|touched| touched.node))?;
            }
        }
        self.enqueue_parts(class, next..partition.count()?, partition)
    }

    /// Asks for the edges of the parts of a class to be counted.
    ///
    /// The largest part can be left out if the edges to the whole class were counted before. The edges to it are then those to
    /// the whole class without those to the other parts.
    fn enqueue_parts(&mut self, class: u32, added: Range<u32>, partition: &Partition) -> Result<(), Unfinished> {
        let mut largest = class;
        for part in added.clone() {
            if partition.class(part)?.length > partition.class(largest)?.length {
                largest = part;
            }
        }
        let is_waiting = self.is_queued.get(class)?;
        for part in [class].into_iter().chain(added) {
            if is_waiting || part != largest {
                self.enqueue(part)?;
            }
        }
        Ok(())
    }

    /// Forgets what was asked for.
    fn clear_queue(&mut self) -> Result<(), Unfinished> {
        while let Some(class) = self.queue.pop() {
            *self.is_queued.get_mut(class)? = false;
        }
        Ok(())
    }
}

/// One edge at a position, as part of a tally.
const fn one_edge(position: Position) -> Tally {
    match position {
        Position::Subject => 1,
        Position::Predicate => 1 << 32,
        Position::Object => 1 << 64,
        Position::Graph => 1 << 96,
    }
}
