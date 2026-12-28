//! Isomorphism of large and of regular datasets, whose nodes look alike.

use anyhow::Context;
use lekton_rdf::{Document, GraphName, Quad, TermId, Triple, iso, iso::IsoErrorKind, vocab::rdf};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    iter::repeat_n,
    ops::Range,
    thread,
};

/// The links of a graph, each from one node to another.
type Links = Vec<(usize, usize)>;

/// A document with a statement for each link, where nodes and statements come in an order that `seed` decides.
fn document(links: &[(usize, usize)], seed: u64) -> anyhow::Result<Document> {
    let count = links.iter().map(|(from, to)| from.max(to) + 1).max().unwrap_or(0);
    let mut document = Document::new();
    let mut nodes = (0..count).map(|_| document.fresh_blank()).collect::<Result<Vec<TermId>, _>>()?;
    mix(&mut nodes, seed);
    let mut triples = Vec::new();
    for (from, to) in links {
        let [from, to] = [from, to].map(|number| nodes.get(*number).copied().context("a link of a node that is not there"));
        triples.push(Triple::new(from?, rdf::REST, to?)?);
    }
    mix(&mut triples, seed);
    document.insert_all(triples)?;
    Ok(document)
}

/// Brings items into an order that has nothing to do with the one they had, and that is the same for the same seed.
fn mix<T: Hash>(items: &mut [T], seed: u64) {
    items.sort_by_cached_key(|item| {
        let mut hasher = DefaultHasher::new();
        (seed, item).hash(&mut hasher);
        hasher.finish()
    });
}

/// Checks the answer for two graphs, under the default budget and in both directions.
fn check(first: &Links, second: &Links, expected: bool) -> anyhow::Result<()> {
    let (first, second) = (document(first, 1)?, document(second, 2)?);
    assert_eq!(iso::isomorphic(&first, &second)?, expected);
    assert_eq!(iso::isomorphic(&second, &first)?, expected);
    Ok(())
}

/// A chain of so many nodes.
fn chain(length: usize) -> Links {
    (1..length).map(|node| (node - 1, node)).collect()
}

/// Separate cycles of these lengths.
fn cycles(lengths: impl IntoIterator<Item = usize>) -> Links {
    let mut links = Links::new();
    let mut start = 0;
    for length in lengths {
        links.extend((0..length).map(|step| (start + step, start + (step + 1) % length)));
        start += length;
    }
    links
}

/// The same links in both directions.
fn both_ways(links: &[(usize, usize)]) -> Links {
    links.iter().flat_map(|(from, to)| [(*from, *to), (*to, *from)]).collect()
}

/// A grid of `side` rows and columns, linked in both directions.
fn grid(side: usize) -> Links {
    let right = (0..side * side).filter(|node| (node + 1) % side != 0).map(|node| (node, node + 1));
    let down = (0..side * (side - 1)).map(|node| (node, node + side));
    both_ways(&right.chain(down).collect::<Links>())
}

/// Every node of one group linked to every node of another.
fn bipartite(first: usize, second: usize) -> Links {
    (0..first).flat_map(|from| (first..first + second).map(move |to| (from, to))).collect()
}

/// A chain of groups of nodes, where every node of a group is linked to every node of the next one.
fn chain_of_groups(length: usize, size: usize) -> Links {
    let between = move |group: usize| (0..size * size).map(move |pair| (group * size + pair / size, (group + 1) * size + pair % size));
    (0..length - 1).flat_map(between).collect()
}

/// Every node linked to every other one.
fn complete(count: usize) -> Links {
    (0..count)
        .flat_map(|from| (0..count).filter(move |to| *to != from).map(move |to| (from, to)))
        .collect()
}

#[test]
fn long_chains_are_compared() -> anyhow::Result<()> {
    check(&chain(20_000), &chain(20_000), true)?;
    // A loop at the end, and a loop one node earlier. Only the far end of the chain tells them apart.
    let with_loop = |node: usize| chain(20_000).into_iter().chain([(node, node)]).collect::<Links>();
    check(&with_loop(19_999), &with_loop(19_999), true)?;
    check(&with_loop(10_000), &with_loop(10_001), false)
}

#[test]
fn lists_of_equal_items_are_compared() -> anyhow::Result<()> {
    let list = |length: usize, seed: u64| -> anyhow::Result<Document> {
        let mut document = document(&chain(length), seed)?;
        let item = document.iri("http://example.com/item")?;
        let ends = document.dataset().iter().flat_map(|quad| [quad.subject(), quad.object()]);
        let items = ends.map(|node| Triple::new(node, rdf::FIRST, item)).collect::<Result<Vec<Triple>, _>>()?;
        document.insert_all(items)?;
        Ok(document)
    };
    assert!(iso::isomorphic(&list(5_000, 3)?, &list(5_000, 4)?)?);
    Ok(())
}

#[test]
fn many_equal_components_are_compared() -> anyhow::Result<()> {
    check(&cycles(repeat_n(2, 20_000)), &cycles(repeat_n(2, 20_000)), true)?;
    check(&cycles(repeat_n(3, 5_000)), &cycles(repeat_n(3, 5_000)), true)?;
    let one_other = || repeat_n(3, 5_000).chain([6]);
    check(&cycles(one_other()), &cycles(one_other()), true)?;
    check(&cycles(one_other()), &cycles(repeat_n(3, 5_002)), false)
}

#[test]
fn components_that_look_alike_are_told_apart() -> anyhow::Result<()> {
    // Every node has one link in and one out, so nothing but the length of its cycle tells it from another.
    let first = [6; 100].into_iter().chain([3; 200]).chain([2; 50]);
    let second = [3; 100].into_iter().chain([2; 50]).chain([6; 100]).chain([3; 100]);
    check(&cycles(first.clone()), &cycles(second), true)?;
    let third = [6; 101].into_iter().chain([3; 198]).chain([2; 50]);
    check(&cycles(first), &cycles(third), false)
}

#[test]
fn components_of_equal_sizes_differ_in_the_sorts_of_their_nodes() -> anyhow::Result<()> {
    // Rings of 3, 3 and 6 on both sides. The nodes with a loop are those of the small rings or those of the large one.
    let with_loops = |nodes: Range<usize>| cycles([3, 3, 6]).into_iter().chain(nodes.map(|node| (node, node))).collect::<Links>();
    check(&with_loops(0..6), &with_loops(0..6), true)?;
    check(&with_loops(0..6), &with_loops(6..12), false)
}

#[test]
fn the_number_of_components_that_look_alike_does_not_matter() -> anyhow::Result<()> {
    let hexagons_first = repeat_n(6, 4_000).chain(repeat_n(3, 8_000));
    let triangles_first = repeat_n(3, 8_000).chain(repeat_n(6, 4_000));
    check(&cycles(hexagons_first.clone()), &cycles(triangles_first), true)?;
    check(&cycles(hexagons_first), &cycles(repeat_n(3, 8_002).chain(repeat_n(6, 3_999))), false)?;
    check(&cycles(2..300), &cycles(2..300), true)
}

#[test]
fn nodes_with_the_same_neighbours_are_exchanged_without_a_search() -> anyhow::Result<()> {
    check(&chain_of_groups(4_000, 2), &chain_of_groups(4_000, 2), true)?;
    check(&chain_of_groups(1_000, 3), &chain_of_groups(1_000, 3), true)?;
    // The last node of the chain gets a loop, or the first one.
    let with_loop = |node: usize| chain_of_groups(1_000, 2).into_iter().chain([(node, node)]).collect::<Links>();
    check(&with_loop(1_999), &with_loop(1_998), true)?;
    check(&with_loop(1_999), &with_loop(0), false)?;
    // Without one link, two nodes of a group are different.
    let mut open = chain_of_groups(1_000, 2);
    open.remove(2_001);
    check(&open, &open, true)?;
    check(&open, &chain_of_groups(1_000, 2).into_iter().skip(1).collect(), false)
}

/// A Latin square as a dataset with a statement for each cell, whose graph is named by the symbol. Rows, columns and symbols
/// are blank nodes. Any two of these stand together in one cell, so only all three positions show that the square is no
/// complete table.
fn latin_square(order: usize, symbol: fn(usize, usize) -> usize, seed: u64) -> anyhow::Result<Document> {
    let mut document = Document::new();
    let mut nodes = (0..3 * order).map(|_| document.fresh_blank()).collect::<Result<Vec<TermId>, _>>()?;
    mix(&mut nodes, seed);
    let node = |number: usize| nodes.get(number).copied().context("a node that the square does not have");
    for (row, column) in (0..order).flat_map(|row| (0..order).map(move |column| (row, column))) {
        let graph = node(2 * order + symbol(row, column))?;
        document.insert(Quad::new(node(row)?, rdf::REST, node(order + column)?, GraphName::Named(graph))?)?;
    }
    Ok(document)
}

#[test]
fn all_three_blank_nodes_of_a_statement_count() -> anyhow::Result<()> {
    let klein = |row, column| row ^ column;
    for seed in 0..20 {
        for (order, cyclic) in [
            (3, (|row, column| (row + column) % 3) as fn(usize, usize) -> usize),
            (4, |row, column| (row + column) % 4),
        ] {
            assert!(iso::isomorphic(
                &latin_square(order, cyclic, seed)?,
                &latin_square(order, cyclic, seed + 1000)?
            )?);
        }
        assert!(iso::isomorphic(&latin_square(4, klein, seed)?, &latin_square(4, klein, seed + 1000)?)?);
        assert!(!iso::isomorphic(
            &latin_square(4, klein, seed)?,
            &latin_square(4, |row, column| (row + column) % 4, seed + 1000)?
        )?);
    }
    Ok(())
}

#[test]
fn a_budget_is_a_bound_for_large_input_too() -> anyhow::Result<()> {
    for links in [chain(1_000), cycles(repeat_n(3, 300)), chain_of_groups(250, 2)] {
        let (first, second) = (document(&links, 3)?, document(&links, 4)?);
        let each = |steps: usize| iso::Options::new().budget((links.len() * steps) as u64).isomorphic(&first, &second);
        assert_eq!(each(100), Ok(true));
        // No comparison can be done in as few steps as there are passes over the input.
        assert_eq!(each(20).map_err(|error| error.kind()), Err(IsoErrorKind::BudgetExceeded));
    }
    Ok(())
}

#[test]
fn two_cycles_differ_from_one_of_twice_the_length() -> anyhow::Result<()> {
    for length in [2, 3, 8, 10, 50, 100, 1_000] {
        check(&cycles([length, length]), &cycles([2 * length]), false)?;
        check(&both_ways(&cycles([length, length])), &both_ways(&cycles([2 * length])), false)?;
        check(&cycles([length, 2 * length]), &cycles([2 * length, length]), true)?;
        check(&both_ways(&cycles([length, 2 * length])), &both_ways(&cycles([2 * length, length])), true)?;
    }
    Ok(())
}

#[test]
fn regular_graphs_are_compared() -> anyhow::Result<()> {
    check(&grid(30), &grid(30), true)?;
    let triangles = both_ways(&cycles(repeat_n(3, 500)));
    check(&triangles, &triangles, true)?;
    check(&triangles, &both_ways(&cycles(repeat_n(3, 498).chain([6]))), false)?;
    check(&bipartite(40, 60), &bipartite(40, 60), true)?;
    check(&bipartite(40, 60), &bipartite(60, 40), false)?;
    check(&complete(60), &complete(60), true)
}

#[test]
fn one_link_moved_makes_a_difference() -> anyhow::Result<()> {
    let mut moved = grid(30);
    let last = moved.len() - 1;
    moved[last].1 = 0;
    check(&grid(30), &moved, false)
}

#[test]
fn no_input_needs_a_deep_stack() -> anyhow::Result<()> {
    // Each node of a complete graph is decided one level below the one before it.
    let documents = [chain(20_000), cycles(repeat_n(2, 10_000)), complete(200)].map(|links| (document(&links, 5), document(&links, 6)));
    let compare = move || -> anyhow::Result<bool> {
        let mut is_equal = true;
        for (first, second) in documents {
            is_equal &= iso::isomorphic(&first?, &second?)?;
        }
        Ok(is_equal)
    };
    let compared = thread::Builder::new().stack_size(128 * 1024).spawn(compare)?.join();
    assert!(compared.unwrap()?);
    Ok(())
}

#[test]
fn a_budget_ends_a_comparison_and_never_changes_an_answer() -> anyhow::Result<()> {
    for (first, second, expected) in [(grid(6), grid(6), true), (cycles([10, 10]), cycles([20]), false)] {
        let (first, second) = (document(&first, 7)?, document(&second, 8)?);
        let answer = |steps: u64| iso::Options::new().budget(steps).isomorphic(&first, &second);
        let enough = (0..32).map(|power| 1 << power).find(|steps| answer(*steps).is_ok()).unwrap();
        for steps in (0..enough).step_by(97) {
            match answer(steps) {
                Ok(is_isomorphic) => assert_eq!(is_isomorphic, expected),
                Err(error) => assert_eq!(error.kind(), IsoErrorKind::BudgetExceeded),
            }
        }
        assert_eq!(answer(enough), Ok(expected));
    }
    Ok(())
}
