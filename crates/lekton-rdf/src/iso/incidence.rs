//! Which blank node stands where in which statement.

use crate::{
    Position,
    Quad,
    TermId,
    iso::{
        budget::{Budget, Unfinished},
        table::Table,
    },
};
use alloc::vec::Vec;

/// The blank nodes and the statements of one dataset as the nodes of a graph.
///
/// The blank nodes have the first numbers, in the order of their ids. The statements follow in their order. An edge joins
/// a statement with the blank node at one of its positions, and each end has it in its list.
#[derive(Debug)]
pub(super) struct Incidence {
    /// The blank nodes.
    blanks: Vec<TermId>,
    /// Where the edges of each node start, and behind them where those of the last one end.
    starts: Table<u32>,
    /// The edges of each node, those of one node side by side.
    edges: Table<Edge>,
}

/// One end of an edge, as the other end sees it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    /// The node at this end.
    pub(super) node: u32,
    /// Where the blank node stands in the statement.
    pub(super) position: Position,
}

/// A blank node at a position of a statement.
struct Use {
    /// The blank node.
    blank: TermId,
    /// The number of the statement among the statements.
    statement: u32,
    /// Where it stands.
    position: Position,
}

impl Incidence {
    /// The number of positions with a blank node that a graph can hold. Each is an edge with two ends, and those are numbered.
    pub(super) const MOST_USES: usize = (u32::MAX / 2) as usize;

    /// The graph of statements that each hold a blank node.
    pub(super) fn new(statements: &[Quad], budget: &mut Budget) -> Result<Incidence, Unfinished> {
        // Every number of a node and of an edge fits if the last ones do. That of a statement is needed first.
        number(statements.len())?;
        budget.spend(statements.len())?;
        let mut uses: Vec<Use> = (0..).zip(statements).flat_map(|(number, quad)| uses(number, *quad)).collect();
        // They are sorted once for the blank nodes and once for the statements.
        budget.spend(uses.len())?;
        budget.spend(uses.len())?;
        uses.sort_unstable_by_key(|entry| (entry.blank, entry.statement));
        let by_blank = || uses.chunk_by(|one, next| one.blank == next.blank);
        let blanks: Vec<TermId> = by_blank().filter_map(<[Use]>::first).map(|entry| entry.blank).collect();

        let blank_count = number(blanks.len())?;
        number(blanks.len().saturating_add(statements.len()))?;
        number(uses.len().saturating_mul(2))?;

        let mut graph = Incidence {
            blanks,
            starts: Table::from(Vec::with_capacity(statements.len())),
            edges: Table::from(Vec::with_capacity(uses.len().saturating_mul(2))),
        };
        graph.starts.push(0);
        let mut ends: Vec<(u32, Edge)> = Vec::with_capacity(uses.len());
        for (node, uses) in (0..).zip(by_blank()) {
            graph.add_node(uses.iter().map(|entry| Edge {
                node: blank_count + entry.statement,
                position: entry.position,
            }))?;
            ends.extend(uses.iter().map(|entry| {
                let edge = Edge {
                    node,
                    position: entry.position,
                };
                (entry.statement, edge)
            }));
        }
        ends.sort_unstable_by_key(|(statement, _)| *statement);
        for edges in ends.chunk_by(|(one, _), (next, _)| one == next) {
            graph.add_node(edges.iter().map(|(_, edge)| *edge))?;
        }
        Ok(graph)
    }

    /// Adds the next node with its edges.
    fn add_node(&mut self, edges: impl Iterator<Item = Edge>) -> Result<(), Unfinished> {
        edges.for_each(|edge| self.edges.push(edge));
        self.starts.push(self.edges.len()?);
        Ok(())
    }

    /// The blank nodes in the order of their numbers.
    pub(super) fn blanks(&self) -> &[TermId] {
        &self.blanks
    }

    /// The number of nodes.
    pub(super) fn node_count(&self) -> Result<u32, Unfinished> {
        self.starts.len()?.checked_sub(1).ok_or(Unfinished)
    }

    /// The edges of a node.
    pub(super) fn edges(&self, node: u32) -> Result<&[Edge], Unfinished> {
        self.edges.range(self.starts.get(node)?, self.starts.get(node + 1)?)
    }
}

/// The blank nodes of the statement with this number.
fn uses(statement: u32, quad: Quad) -> impl Iterator<Item = Use> {
    let positions = [Position::Subject, Position::Predicate, Position::Object, Position::Graph];
    positions.into_iter().filter_map(move |position| {
        let blank = quad.term(position).filter(|term| term.is_blank())?;
        Some(Use { blank, statement, position })
    })
}

/// A count as the number of a node or an edge.
fn number(count: usize) -> Result<u32, Unfinished> {
    u32::try_from(count).map_err(|_| Unfinished)
}
