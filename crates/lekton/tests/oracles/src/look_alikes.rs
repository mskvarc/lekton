//! Pairs of graphs that look alike in every simple count, with the verdict that follows from how they are built.
//!
//! Each graph is regular, so counting the neighbours of nodes tells none of them apart. A comparison has to search, and the
//! pairs that are not isomorphic make it search everything.
//!
//! - [`Graph`]: nodes and undirected edges, with a colour for each node where the family has one.
//! - [`LookAlikes`] and [`look_alikes`]: two graphs and the verdict on them, and every such pair.
//! - [`rook`], [`shrikhande`] and [`frucht`]: single graphs.

mod cai_fuerer_immerman;
mod graph;
mod strongly_regular;
mod without_symmetry;

use crate::{
    isomorphism::Verdict,
    look_alikes::{
        cai_fuerer_immerman::{Base, Colours},
        strongly_regular::{chang, latin_square, paley, projective_plane, triangular},
    },
};

pub use crate::look_alikes::{
    graph::Graph,
    strongly_regular::{rook, shrikhande},
    without_symmetry::frucht,
};

/// Two graphs and the verdict on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookAlikes {
    /// A name for messages, which no other pair has.
    pub name: String,
    /// The verdict.
    pub verdict: Verdict,
    /// The first graph.
    pub left: Graph,
    /// The second graph.
    pub right: Graph,
}

/// Every pair, always the same ones in the same order.
#[must_use]
pub fn look_alikes() -> Vec<LookAlikes> {
    let mut pairs = strongly_regular_pairs();
    pairs.extend(cai_fuerer_immerman_pairs());
    pairs.push(pair("frucht", Verdict::Isomorphic, frucht(), frucht()));
    // Few of its nodes are decided by one pair, and a wrong pair far from the others shows late. Colours would help here.
    let prism = Base::generalized_petersen(50, 1).graph(&[], Colours::Role).with_colours(Vec::new());
    pairs.push(pair("prism-50", Verdict::Isomorphic, prism.clone(), prism));
    pairs
}

/// Pairs of strongly regular graphs, and graphs with many symmetries paired with themselves.
fn strongly_regular_pairs() -> Vec<LookAlikes> {
    let cyclic = || latin_square(4, |row, column| (row + column) % 4);
    let klein = || latin_square(4, |row, column| row ^ column);
    let eights = || {
        [
            ("triangular", triangular(8)),
            ("chang-1", chang(&[2; 4])),
            ("chang-2", chang(&[8])),
            ("chang-3", chang(&[3, 5])),
        ]
    };
    let mut pairs = vec![
        pair("rook-shrikhande", Verdict::Distinct, rook(4), shrikhande()),
        pair("latin-cyclic-klein", Verdict::Distinct, cyclic(), klein()),
        // A node of the one graph fits a node of the other at first, and what follows from the pair shows that it does not.
        pair(
            "rook-beside-shrikhande",
            Verdict::Isomorphic,
            rook(4).beside(&shrikhande()),
            shrikhande().beside(&rook(4)),
        ),
        pair(
            "rook-twice-rook-beside-shrikhande",
            Verdict::Distinct,
            rook(4).beside(&rook(4)),
            rook(4).beside(&shrikhande()),
        ),
    ];
    // Which two graphs are linked shows only after both of them were compared.
    let mixed = || rook(4).linked(&shrikhande());
    let alike = || rook(4).linked(&rook(4)).beside(&shrikhande().linked(&shrikhande()));
    for (name, verdict, left, right) in [
        ("links-mixed", Verdict::Isomorphic, mixed().beside(&mixed()), mixed().beside(&mixed())),
        ("links-alike", Verdict::Isomorphic, alike(), alike()),
        ("links-of-all-kinds", Verdict::Isomorphic, mixed().beside(&alike()), alike().beside(&mixed())),
        ("links-mixed-alike", Verdict::Distinct, mixed().beside(&mixed()), alike()),
    ] {
        pairs.push(pair(name, verdict, left, right));
    }
    for (place, (name, graph)) in eights().into_iter().enumerate() {
        for (other_name, other) in eights().into_iter().skip(place + 1) {
            pairs.push(pair(&format!("{name}-{other_name}"), Verdict::Distinct, graph.clone(), other));
        }
    }
    let alone = [
        ("rook", rook(4)),
        ("shrikhande", shrikhande()),
        ("latin-cyclic", cyclic()),
        ("latin-klein", klein()),
    ];
    let paley = [13, 29, 61, 101].map(|order| (format!("paley-{order}"), paley(order)));
    let planes = [2, 3, 5, 7, 11].map(|order| (format!("plane-{order}"), projective_plane(order)));
    let named = alone.into_iter().chain(eights()).map(|(name, graph)| (name.to_owned(), graph));
    pairs.extend(
        named
            .chain(paley)
            .chain(planes)
            .map(|(name, graph)| pair(&name, Verdict::Isomorphic, graph.clone(), graph)),
    );
    pairs
}

/// Pairs after Cai, Fuerer and Immerman, where the number of twisted edges of the base decides.
fn cai_fuerer_immerman_pairs() -> Vec<LookAlikes> {
    let bases = [
        ("complete-4", Base::complete(4)),
        ("bipartite-3-3", Base::bipartite(3, 3)),
        ("petersen", Base::generalized_petersen(5, 2)),
        ("desargues", Base::generalized_petersen(10, 3)),
        ("petersen-30-11", Base::generalized_petersen(30, 11)),
    ];
    let mut pairs = Vec::new();
    for (name, base) in bases {
        for (colours_name, colours) in [("by-vertex", Colours::Vertex), ("by-role", Colours::Role)] {
            let plain = base.graph(&[], colours);
            let last = base.edge_count() - 1;
            for (twists, verdict, twisted) in [
                ("one-twist", Verdict::Distinct, base.graph(&[0], colours)),
                ("two-twists", Verdict::Isomorphic, base.graph(&[0, last], colours)),
                ("no-twist", Verdict::Isomorphic, plain.clone()),
            ] {
                pairs.push(pair(&format!("{name}-{colours_name}-{twists}"), verdict, plain.clone(), twisted));
            }
        }
    }
    pairs
}

/// The pair of these graphs.
fn pair(name: &str, verdict: Verdict, left: Graph, right: Graph) -> LookAlikes {
    LookAlikes {
        name: name.to_owned(),
        verdict,
        left,
        right,
    }
}

#[cfg(test)]
mod tests;
