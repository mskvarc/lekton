//! Every dataset of a few statements between a few blank nodes, and which of them are the same but for the labels.
//!
//! What decides is a look at every order of the nodes, which is short, slow and shares nothing with `lekton`.

use std::{fmt::Write, iter};

/// A statement between numbered blank nodes, all with one predicate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Statement {
    /// The subject.
    subject: usize,
    /// The object.
    object: usize,
    /// The graph name, or `None` for the default graph.
    graph: Option<usize>,
}

/// The datasets that are made of some parts, each of which is there or not. A dataset is a number with a bit for each part.
#[derive(Debug, Clone)]
pub struct Family {
    /// The statements of each part.
    parts: Vec<Vec<Statement>>,
    /// For each order of the nodes, the part that each part becomes.
    orders: Vec<Vec<usize>>,
}

impl Family {
    /// Every graph between so many nodes, which can point to themselves. Such graphs are also known as binary relations.
    #[must_use]
    pub fn relations(nodes: usize) -> Family {
        Family::new(
            nodes,
            pairs(nodes).map(|(subject, object)| vec![Statement { subject, object, graph: None }]).collect(),
        )
    }

    /// Every graph between so many nodes in which a statement comes with the one the other way round, and no node points to itself.
    #[must_use]
    pub fn undirected(nodes: usize) -> Family {
        let link = |subject, object| Statement { subject, object, graph: None };
        let edges = pairs(nodes).filter(|(one, two)| one < two);
        Family::new(nodes, edges.map(|(one, two)| vec![link(one, two), link(two, one)]).collect())
    }

    /// Every dataset between so many nodes, which can also name the graph of a statement.
    #[must_use]
    pub fn datasets(nodes: usize) -> Family {
        let statements = pairs(nodes).flat_map(|(subject, object)| {
            let names = iter::once(None).chain((0..nodes).map(Some));
            names.map(move |graph| vec![Statement { subject, object, graph }])
        });
        Family::new(nodes, statements.collect())
    }

    /// The family of these parts.
    fn new(nodes: usize, parts: Vec<Vec<Statement>>) -> Family {
        let renamed = |names: &[usize], part: &[Statement]| -> Option<Vec<Statement>> {
            let name = |node: usize| names.get(node).copied();
            let rename = |statement: &Statement| {
                Some(Statement {
                    subject: name(statement.subject)?,
                    object: name(statement.object)?,
                    graph: match statement.graph {
                        Some(graph) => Some(name(graph)?),
                        None => None,
                    },
                })
            };
            part.iter().map(rename).collect()
        };
        let place = |statements: Vec<Statement>| {
            let is_same = |part: &Vec<Statement>| part.len() == statements.len() && statements.iter().all(|statement| part.contains(statement));
            parts.iter().position(is_same)
        };
        let orders = orders(nodes).into_iter();
        let orders = orders
            .filter_map(|names| parts.iter().map(|part| place(renamed(&names, part)?)).collect())
            .collect();
        Family { parts, orders }
    }

    /// The datasets of at most so many parts, the empty one first.
    pub fn members(&self, most: usize) -> impl Iterator<Item = u64> {
        let end = 1_u64 << self.parts.len();
        (0..=most).flat_map(move |count| {
            // The next larger number with as many bits, after Gosper.
            iter::successors(Some((1_u64 << count) - 1), |last| {
                let lowest = last & last.wrapping_neg();
                let carried = last.checked_add(lowest)?;
                Some((((carried ^ last) >> 2).checked_div(lowest)?) | carried)
            })
            .take_while(move |member| *member < end)
        })
    }

    /// The least number of a dataset that is this one but for the labels. Two datasets are the same but for their labels exactly if
    /// they have the same one.
    #[must_use]
    pub fn representative(&self, dataset: u64) -> u64 {
        let moved = |order: &Vec<usize>| {
            let parts = order.iter().enumerate().filter(|(part, _)| dataset >> part & 1 == 1);
            parts.fold(0, |moved, (_, part)| moved | 1 << part)
        };
        self.orders.iter().map(moved).min().unwrap_or(dataset)
    }

    /// The number of statements.
    #[must_use]
    pub const fn size(dataset: u64) -> u32 {
        dataset.count_ones()
    }

    /// The N-Quads text of a dataset.
    #[must_use]
    pub fn text(&self, dataset: u64) -> String {
        let mut text = String::new();
        let parts = self.parts.iter().enumerate().filter(|(part, _)| dataset >> part & 1 == 1);
        for (_, part) in parts {
            for Statement { subject, object, graph } in part {
                let graph = graph.map(|graph| format!(" _:n{graph}")).unwrap_or_default();
                // Writing into a string does not fail.
                let _ = writeln!(text, "_:n{subject} <http://e.x/p> _:n{object}{graph} .");
            }
        }
        text
    }
}

/// Every pair of numbers below `count`.
fn pairs(count: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..count).flat_map(move |one| (0..count).map(move |two| (one, two)))
}

/// Every order of the numbers below `count`.
fn orders(count: usize) -> Vec<Vec<usize>> {
    (0..count).fold(vec![Vec::new()], |orders, number| {
        let longer = |order: Vec<usize>| {
            (0..=order.len()).map(move |place| {
                let (before, after) = order.split_at(place);
                [before, &[number], after].concat()
            })
        };
        orders.into_iter().flat_map(longer).collect()
    })
}

#[cfg(test)]
mod tests {
    use crate::small_datasets::{Family, orders};
    use std::collections::BTreeSet;

    /// The number of datasets that differ in more than their labels.
    fn classes(family: &Family, most: usize) -> usize {
        family
            .members(most)
            .map(|dataset| family.representative(dataset))
            .collect::<BTreeSet<u64>>()
            .len()
    }

    #[test]
    fn every_order_is_there_once() {
        for (count, expected) in [(0, 1), (1, 1), (3, 6), (5, 120)] {
            assert_eq!(orders(count).into_iter().collect::<BTreeSet<_>>().len(), expected);
        }
    }

    #[test]
    fn every_member_is_there_once() {
        let family = Family::relations(3);
        let members: Vec<u64> = family.members(9).collect();
        assert_eq!(members.iter().collect::<BTreeSet<_>>().len(), 512);
        assert_eq!(members.len(), 512);
        assert_eq!(family.members(2).count(), 1 + 9 + 36);
    }

    #[test]
    fn there_are_as_many_graphs_as_published() {
        // The sequences A000595 and A000088 of the On-Line Encyclopedia of Integer Sequences.
        assert_eq!([0, 1, 2, 3].map(|nodes| classes(&Family::relations(nodes), 9)), [1, 2, 10, 104]);
        assert_eq!([1, 2, 3, 4, 5].map(|nodes| classes(&Family::undirected(nodes), 10)), [1, 2, 4, 11, 34]);
    }

    #[test]
    fn the_text_has_every_statement() {
        let family = Family::datasets(2);
        assert_eq!(family.text(0b11), "_:n0 <http://e.x/p> _:n0 .\n_:n0 <http://e.x/p> _:n0 _:n0 .\n");
        assert_eq!(Family::undirected(2).text(1), "_:n0 <http://e.x/p> _:n1 .\n_:n1 <http://e.x/p> _:n0 .\n");
    }
}
