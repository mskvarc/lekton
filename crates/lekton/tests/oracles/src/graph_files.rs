//! The two formats in which collections of graphs are published.

use crate::look_alikes::Graph;

/// Reads a graph in the format DIMACS. A line `p edge` has the number of nodes, a line `e` two nodes that are joined, and a line `n` a
/// node and its colour. The nodes are numbered from 1.
#[must_use]
pub fn read_dimacs(text: &str) -> Option<Graph> {
    let mut count = 0;
    let mut edges = Vec::new();
    let mut colours = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let kind = words.next();
        let mut number = || words.next().and_then(|word| word.parse::<usize>().ok());
        match kind {
            Some("p") => {
                // The word `edge`.
                let _ = number();
                count = number()?;
            }
            Some("e") => edges.push((number()?.checked_sub(1)?, number()?.checked_sub(1)?)),
            Some("n") => {
                colours.resize(count, 0);
                let node = number()?.checked_sub(1)?;
                *colours.get_mut(node)? = number()?;
            }
            Some(_) | None => {}
        }
    }
    Some(Graph::of_edges(count, edges)?.with_colours(colours))
}

/// Reads a graph in the format graph6, which has up to 62 nodes here.
///
/// The first character is the number of nodes, and each other one holds six bits, all from `?` on. The bits say for each node
/// whether it is joined to the nodes before it.
#[must_use]
pub fn read_graph6(line: &str) -> Option<Graph> {
    let mut values = line.bytes().map(|byte| byte.checked_sub(b'?').filter(|value| *value < 64));
    let count = usize::from(values.next()??);
    let values: Vec<u8> = values.collect::<Option<_>>()?;
    let mut bits = values.into_iter().flat_map(|value| (0..6).rev().map(move |place| value >> place & 1 == 1));
    let mut edges = Vec::new();
    for later in 0..count {
        for earlier in 0..later {
            if bits.next()? {
                edges.push((earlier, later));
            }
        }
    }
    Graph::of_edges(count, edges)
}

#[cfg(test)]
mod tests {
    use crate::graph_files::{read_dimacs, read_graph6};

    #[test]
    fn a_dimacs_file_gives_its_edges_and_colours() {
        let graph = read_dimacs("c a comment\np edge 3 2\nn 2 7\ne 2 1\ne 2 3\n").unwrap();
        assert_eq!((graph.node_count(), graph.edges(), graph.colours()), (3, &[(0, 1), (1, 2)][..], &[0, 7, 0][..]));
        assert_eq!(read_dimacs("p edge 1 1\ne 1 2\n"), None);
    }

    #[test]
    fn a_graph6_line_gives_its_edges() {
        // The example of the description of the format, a path between five nodes.
        let graph = read_graph6("DQc").unwrap();
        assert_eq!((graph.node_count(), graph.edges()), (5, &[(0, 2), (1, 3), (0, 4), (3, 4)][..]));
        assert_eq!(read_graph6("D"), None);
    }
}
