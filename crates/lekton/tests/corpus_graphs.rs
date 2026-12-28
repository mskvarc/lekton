//! Isomorphism and canonicalization on published collections of graphs, which `tests/corpus/fetch.sh` brings.
#![cfg(all(feature = "canon", feature = "nquads"))]

use anyhow::Context;
use lekton::{
    canon,
    canon::CanonErrorKind,
    nquads::parse,
    rdf::{Document, iso, iso::IsoErrorKind},
};
use lekton_oracles::{
    corpus::{files, source},
    graph_files::{read_dimacs, read_graph6},
    look_alikes::Graph,
    parallel,
    relabelling::scrambled,
};
use std::{collections::BTreeSet, fs, path::PathBuf};

/// The families of graphs that programs for graph isomorphism are measured with, each with the number of its graphs and of those that
/// are compared with a copy within the default budget.
const FAMILIES: [(&str, usize, usize); 22] = [
    ("graphs-ag", 23, 23),
    ("graphs-cfi", 91, 91),
    ("graphs-cmz", 46, 46),
    ("graphs-grid", 39, 39),
    ("graphs-grid-w", 39, 39),
    ("graphs-had", 18, 17),
    ("graphs-had-sw", 51, 4),
    ("graphs-k", 99, 99),
    ("graphs-kef", 11, 11),
    ("graphs-latin", 29, 29),
    ("graphs-latin-sw", 110, 55),
    ("graphs-lattice", 27, 27),
    ("graphs-mz", 25, 20),
    ("graphs-mz-aug", 25, 23),
    ("graphs-mz-aug2", 24, 24),
    ("graphs-paley", 53, 53),
    ("graphs-pg", 23, 23),
    ("graphs-pp", 45, 21),
    ("graphs-rnd-3-reg", 27, 27),
    ("graphs-sts", 25, 17),
    ("graphs-sts-sw", 88, 66),
    ("graphs-triang", 27, 27),
];

/// The document of a graph, in an order that `seed` decides.
fn document(graph: &Graph, seed: u64) -> anyhow::Result<Document> {
    Ok(graph.document(seed)?.0)
}

/// The graphs of a file in the format graph6.
fn graphs(source_name: &str, file: &str) -> anyhow::Result<Option<Vec<Graph>>> {
    let Some(folder) = source(source_name) else { return Ok(None) };
    let text = fs::read_to_string(folder.join(file))?;
    text.lines()
        .map(|line| read_graph6(line).with_context(|| line.to_owned()))
        .collect::<anyhow::Result<_>>()
        .map(Some)
}

/// Whether a comparison found an answer, which has to be the expected one.
fn is_answered(answer: Result<bool, iso::IsoError>, expected: bool) -> anyhow::Result<bool> {
    match answer {
        Ok(answer) => {
            anyhow::ensure!(answer == expected, "the answer is {answer}");
            Ok(true)
        }
        Err(error) => {
            anyhow::ensure!(error.kind() == IsoErrorKind::BudgetExceeded, "{error}");
            Ok(false)
        }
    }
}

#[test]
fn copies_of_hard_graphs_are_never_told_apart() -> anyhow::Result<()> {
    for (name, count, least) in FAMILIES {
        let Some(folder) = source(name) else { return Ok(()) };
        let mut paths = files(&folder, &[""])?;
        paths.retain(|path| !path.ends_with(".fetched-by-lekton"));
        let answers = parallel::map(&paths, 8, |path: &PathBuf| {
            let graph = read_dimacs(&fs::read_to_string(path)?).context("the file has no graph")?;
            is_answered(iso::isomorphic(&document(&graph, 1)?, &document(&graph, 2)?), true).with_context(|| path.display().to_string())
        });
        let answers = answers.into_iter().collect::<anyhow::Result<Vec<bool>>>()?;
        let answered = answers.iter().filter(|is_answered| **is_answered).count();
        assert_eq!(answers.len(), count, "{name}");
        assert!(answered >= least, "{name}: only {answered} of {count} are compared, and not {least}");
    }
    Ok(())
}

#[test]
fn strongly_regular_graphs_with_the_same_numbers_are_told_apart() -> anyhow::Result<()> {
    // Each file has every graph with its numbers once, so no two are isomorphic.
    for (file, count) in [
        ("sr251256.g6", 15),
        ("sr261034.g6", 10),
        ("sr281264.g6", 4),
        ("sr291467.g6", 41),
        ("sr351899.g6", 227),
        ("sr361446.g6", 180),
        ("sr401224.g6", 28),
    ] {
        let Some(graphs) = graphs("strongly-regular", file)? else { return Ok(()) };
        assert_eq!(graphs.len(), count, "{file}");
        let documents = graphs.iter().map(|graph| document(graph, 1)).collect::<anyhow::Result<Vec<Document>>>()?;
        let places: Vec<usize> = (0..graphs.len()).collect();
        let answers = parallel::map(&places, 8, |place| {
            let mut is_told = is_answered(iso::isomorphic(&documents[*place], &document(&graphs[*place], 2)?), true)?;
            // Each graph of the large files is compared with a part of the others, because all pairs take a minute.
            for other in documents[place + 1..].iter().take(41) {
                is_told &= is_answered(iso::isomorphic(&documents[*place], other), false)?;
            }
            anyhow::Ok(is_told)
        });
        let answers = answers.into_iter().collect::<anyhow::Result<Vec<bool>>>()?;
        assert!(answers.iter().all(|is_told| *is_told), "{file}: a comparison ran out of steps");
    }
    Ok(())
}

#[test]
fn every_graph_with_seven_or_eight_nodes_has_a_form_of_its_own() -> anyhow::Result<()> {
    // The last number is that of the graphs with too many nodes that look alike, which is the one in which all nodes are joined.
    for (file, count, most_refused) in [("graph7.g6", 1_044, 0), ("graph8.g6", 12_346, 1)] {
        let Some(graphs) = graphs("small-graphs", file)? else { return Ok(()) };
        let forms = parallel::map(&graphs, 8, |graph| {
            // A node without an edge is in no statement. Its colour keeps it.
            let graph = graph.clone().with_colours(vec![0; graph.node_count()]);
            let document = parse(&document(&graph, 1)?.to_string())?;
            let copy = parse(&scrambled(&document))?;
            match (canon::canonicalize(&document), canon::canonicalize(&copy)) {
                (Ok(form), Ok(of_copy)) => {
                    anyhow::ensure!(form.as_str() == of_copy.as_str(), "a copy of\n{document}has another form");
                    Ok(Some(form.into_string()))
                }
                // The number of steps depends on the order of the nodes.
                (Ok(_), Err(error)) | (Err(error), Ok(_) | Err(_)) => {
                    anyhow::ensure!(error.kind() == CanonErrorKind::BudgetExceeded, "{error}");
                    Ok(None)
                }
            }
        });
        let forms = forms.into_iter().collect::<anyhow::Result<Vec<Option<String>>>>()?;
        let found: Vec<&String> = forms.iter().flatten().collect();
        let refused = forms.len() - found.len();
        assert!(
            forms.len() == count && refused <= most_refused,
            "{file}: {refused} of {} are refused",
            forms.len()
        );
        assert_eq!(found.iter().collect::<BTreeSet<_>>().len(), found.len(), "{file}: two graphs have one form");
    }
    Ok(())
}

/// Pairs of files of another suite and whether they hold the same graph.
const PAIRS: [(&str, &str, bool); 14] = [
    ("cycle", "cycle-renamed", true),
    ("cycle", "cycle-different", false),
    ("rdfdiff-ground-from", "rdfdiff-ground-lang", true),
    ("rdfdiff-ground-from", "rdfdiff-ground-to", false),
    ("rdfdiff-reordered-a", "rdfdiff-reordered-b", true),
    ("rdfdiff-incoming-swap-a", "rdfdiff-incoming-swap-b", false),
    ("rdfdiff-anchored-loops", "rdfdiff-anchored-cycle", false),
    ("rdfdiff-outgoing-swap-a", "rdfdiff-outgoing-swap-b", false),
    ("rdfdiff-nul-a", "rdfdiff-nul-b", false),
    ("rdfdiff-symmetric-a", "rdfdiff-symmetric-b", false),
    ("rdfdiff-ring", "rdfdiff-ring-renamed", true),
    ("rdfdiff-ring", "rdfdiff-triangles", false),
    ("rdfdiff-prism", "rdfdiff-bipartite", false),
    ("rdfdiff-backtrack-a", "rdfdiff-backtrack-b", true),
];

#[test]
fn pairs_of_another_suite_get_their_verdicts() -> anyhow::Result<()> {
    let Some(folder) = source("raptor") else { return Ok(()) };
    let read = |name: &str| anyhow::Ok(parse(&fs::read_to_string(folder.join(format!("tests/ntriples/{name}.nt")))?)?);
    for (one, other, expected) in PAIRS {
        let (one, other) = (read(one)?, read(other)?);
        assert_eq!(iso::isomorphic(&one, &other)?, expected, "{one}and\n{other}");
        assert_eq!(iso::isomorphic(&other, &one)?, expected, "{other}and\n{one}");
        let forms = [canon::canonicalize(&one)?, canon::canonicalize(&other)?];
        assert_eq!(forms[0].as_str() == forms[1].as_str(), expected, "{one}and\n{other}");
    }
    Ok(())
}
