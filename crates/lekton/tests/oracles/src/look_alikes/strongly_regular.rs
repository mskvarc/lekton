//! Graphs in which any two joined nodes have equally many common neighbours, and so have any two that are not joined.
//!
//! Two such graphs of the same size with the same three numbers cannot be told apart by counting neighbours, also after one
//! node was marked.

use crate::look_alikes::Graph;

/// The squares of a chess board of this side, joined where a rook moves from one to the other.
#[must_use]
pub fn rook(side: usize) -> Graph {
    Graph::of_rule(&squares(side), |one, other| one.0 == other.0 || one.1 == other.1)
}

/// The Shrikhande graph, which has the numbers of the rook's graph of side 4 and is not isomorphic to it. No four of its nodes
/// are all joined to each other.
#[must_use]
pub fn shrikhande() -> Graph {
    let is_step = |from: usize, to: usize, step: usize| (from + step) % 4 == to;
    let leads_to = |one: &(usize, usize), other: &(usize, usize)| {
        let steps = [(1, 0), (0, 1), (1, 1)];
        steps
            .into_iter()
            .any(|(right, down)| is_step(one.0, other.0, right) && is_step(one.1, other.1, down))
    };
    Graph::of_rule(&squares(4), |one, other| leads_to(one, other) || leads_to(other, one))
}

/// The cells of a Latin square, joined if they share the row, the column or the symbol. The squares of the two groups of
/// order 4 give graphs with the same numbers that are not isomorphic.
pub(super) fn latin_square(order: usize, symbol: impl Fn(usize, usize) -> usize) -> Graph {
    let cells: Vec<_> = squares(order).into_iter().map(|(row, column)| [row, column, symbol(row, column)]).collect();
    Graph::of_rule(&cells, |one, other| one.iter().zip(other).any(|(value, same)| value == same))
}

/// The pairs of so many things, joined if they share one.
pub(super) fn triangular(count: usize) -> Graph {
    switched(count, &[])
}

/// One of the three Chang graphs, which have the numbers of the triangular graph of 8 and are isomorphic neither to it nor to
/// each other. Each comes from switching the pairs that are the edges of separate cycles over the 8 things, where a cycle of
/// length 2 is a single edge.
pub(super) fn chang(cycles: &[usize]) -> Graph {
    let mut switched_pairs = Vec::new();
    let mut start = 0;
    for length in cycles {
        for step in 0..*length {
            let (one, other) = (start + step, start + (step + 1) % length);
            switched_pairs.push((one.min(other), one.max(other)));
        }
        start += length;
    }
    switched(8, &switched_pairs)
}

/// The numbers below a prime that is one more than a multiple of 4, joined if their difference is a square.
pub(super) fn paley(prime: usize) -> Graph {
    let numbers: Vec<usize> = (0..prime).collect();
    let is_square = |number: usize| (1..prime).any(|root| root * root % prime == number);
    Graph::of_rule(&numbers, |one, other| is_square(other - one))
}

/// The points and the lines of the projective plane over a prime field, joined if the point is on the line.
pub(super) fn projective_plane(prime: usize) -> Graph {
    // Each point has one triple of coordinates whose first one that is not 0 is 1, and so has each line.
    let affine = squares(prime).into_iter().map(|(second, third)| [1, second, third]);
    let triples: Vec<[usize; 3]> = affine.chain((0..prime).map(|third| [0, 1, third])).chain([[0, 0, 1]]).collect();
    let nodes: Vec<(bool, [usize; 3])> = [false, true]
        .into_iter()
        .flat_map(|is_line| triples.iter().map(move |triple| (is_line, *triple)))
        .collect();
    Graph::of_rule(&nodes, |(is_line, one), (is_other_line, other)| {
        is_line != is_other_line && one.iter().zip(other).map(|(first, second)| first * second).sum::<usize>() % prime == 0
    })
}

/// The triangular graph, where every edge between a pair that is switched and one that is not is taken away and every such
/// pair without an edge gets one.
fn switched(count: usize, switched_pairs: &[(usize, usize)]) -> Graph {
    let pairs: Vec<_> = squares(count).into_iter().filter(|(one, other)| one < other).collect();
    Graph::of_rule(&pairs, |one, other| {
        let shares_thing = one.0 == other.0 || one.0 == other.1 || one.1 == other.0 || one.1 == other.1;
        shares_thing != (switched_pairs.contains(one) != switched_pairs.contains(other))
    })
}

/// Every pair of numbers below `side`.
fn squares(side: usize) -> Vec<(usize, usize)> {
    (0..side).flat_map(|row| (0..side).map(move |column| (row, column))).collect()
}
