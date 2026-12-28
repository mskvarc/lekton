//! Which nodes can change places.

use crate::canonicalization::{
    issuer::Issuer,
    mentions::{Mentions, Node},
    neighbours::Neighbours,
    twins::Twins,
};
use alloc::{borrow::ToOwned, string::String, vec, vec::Vec};
use lekton_rdf::Document;

/// The twins of a text, in which the nodes with these labels have a canonical identifier.
struct Example {
    /// The text.
    document: Document,
    /// Its statements by node.
    mentions: Mentions,
    /// Its twins.
    twins: Twins,
}

impl Example {
    /// Finds the twins.
    fn new(text: &str, canonical: &[&str]) -> Example {
        let document = lekton_nquads::parse(text).unwrap();
        let mentions = Mentions::new(document.dataset());
        let neighbours = Neighbours::new(&mentions, document.dictionary()).unwrap();
        let mut issuer = Issuer::new(mentions.blanks().len());
        for label in canonical {
            issuer.issue(mentions.node(document.blank_scope().get(label).unwrap()).unwrap()).unwrap();
        }
        let twins = Twins::new(&mentions, &neighbours, &issuer).unwrap();
        Example { document, mentions, twins }
    }

    /// The node with a label.
    fn node(&self, label: &str) -> Node {
        self.mentions.node(self.document.blank_scope().get(label).unwrap()).unwrap()
    }

    /// The labels of the nodes that can change places with a node, itself included.
    fn twins(&self, label: &str) -> Vec<String> {
        let twin = |node: Node| self.twins.first(node).unwrap();
        let labels = self.document.blank_scope();
        let nodes = Node::all()
            .zip(self.mentions.blanks())
            .filter(|(node, _)| twin(*node) == twin(self.node(label)));
        let mut twins: Vec<String> = nodes.map(|(_, blank)| labels.label(*blank).unwrap().to_owned()).collect();
        twins.sort_unstable();
        twins
    }
}

#[test]
fn nodes_on_a_circle_are_no_twins() {
    let example = Example::new("_:a <x:p> _:b .\n_:b <x:p> _:c .\n_:c <x:p> _:a .\n_:a <x:p> _:d .\n_:a <x:p> _:e .\n", &[]);
    assert!(["a", "b", "c"].iter().all(|label| example.twins(label) == [*label]));
    assert_eq!(example.twins("d"), ["d", "e"]);
}

#[test]
fn nodes_hang_from_different_nodes_once_the_one_between_them_has_an_identifier() {
    let text = "_:a <x:p> _:b .\n_:b <x:p> _:c .\n_:b <x:p> _:d .\n_:c <x:v> \"1\" .\n_:d <x:v> \"1\" .\n";
    assert_eq!(Example::new(text, &[]).twins("c"), ["c", "d"]);
    assert_eq!(Example::new(text, &["b"]).twins("c"), ["c"]);
}

#[test]
fn the_two_ends_of_a_list_are_no_twins() {
    let example = Example::new("_:a <x:r> _:b .\n_:c <x:r> _:b .\n_:c <x:r> _:d .\n", &[]);
    assert!(["a", "b", "c", "d"].iter().all(|label| example.twins(label) == [*label]));
}

#[test]
fn nodes_with_the_same_statements_can_change_places() {
    let example = Example::new(
        "_:a <x:p> _:x1 .\n_:a <x:p> _:x2 .\n_:a <x:p> _:x3 .\n_:x3 <x:v> \"1\" .\n_:a <x:q> _:x4 .\n_:x5 <x:p> _:a .\n\
         _:a <x:p> _:x6 <x:g> .\n_:a <x:p> _:b .\n_:b <x:p> _:y1 .\n_:b <x:p> _:y2 .\n",
        &[],
    );
    assert_eq!(example.twins("x1"), ["x1", "x2"]);
    assert_eq!(example.twins("y1"), ["y1", "y2"]);
    for label in ["x3", "x4", "x5", "x6", "a", "b"] {
        assert_eq!(example.twins(label), [label]);
    }
}

#[test]
fn nodes_can_change_places_with_all_that_hangs_from_them() {
    let row = |name: &str, value: &str| {
        let lines = ["_:a <x:p> _:N", "_:N <x:p> _:Nc", "_:N <x:p> _:Nd", "_:Nc <x:v> \"1\"", "_:Nd <x:v> \"V\""];
        let lines = lines.map(|line| line.replace('N', name).replace('V', value) + " .\n");
        lines.concat()
    };
    let example = Example::new(&[row("k", "2"), row("l", "2"), row("m", "3")].concat(), &[]);
    assert_eq!(example.twins("k"), ["k", "l"]);
    assert_eq!(example.twins("m"), ["m"]);
    // They have the same shape, but they hang from different nodes.
    assert_eq!(example.twins("kc"), ["kc"]);
}

#[test]
fn neighbours_of_each_other_do_not_change_places() {
    let nodes = ["a", "b", "c", "d"];
    let mut lines = vec![];
    for one in nodes {
        lines.extend(
            nodes
                .iter()
                .filter(|other| **other != one)
                .map(|other| ["_:", one, " <x:p> _:", other, " .\n"].concat()),
        );
    }
    let example = Example::new(&lines.concat(), &[]);
    assert!(nodes.iter().all(|node| example.twins(node) == [*node]));
}
