//! Datasets that are made to take long.

use lekton_canon::{CanonErrorKind, Options, canonicalize};
use lekton_nquads::parse;
use lekton_rdf::Document;
use std::{fmt::Write, thread};

/// The kind of the error under a budget, or `None` if there is a canonical form.
fn refusal(document: &Document, steps: u64) -> Option<CanonErrorKind> {
    Options::new().budget(steps).canonicalize(document).err().map(|error| error.kind())
}

/// Nodes in a circle, each of which points to the next one.
fn ring(count: usize) -> anyhow::Result<Document> {
    let mut text = String::new();
    for node in 0..count {
        writeln!(text, "_:n{node} <http://example.com/next> _:n{} .", (node + 1) % count)?;
    }
    Ok(parse(&text)?)
}

/// Two circles, each with a node that points to all others of its circle, and with one node that differs from the rest.
///
/// The hashes of the IRIs decide whether the walk around a circle comes before the node in its middle. It does for 11, 12
/// and 30 nodes, and it does not for 300.
fn rings_with_hubs(count: usize, names: [&str; 2]) -> anyhow::Result<Document> {
    let mut text = String::new();
    for name in names {
        writeln!(text, "_:{name}0 <http://e/k3> \"first\" .")?;
        for node in 0..count {
            writeln!(text, "_:{name}hub <http://e/p> _:{name}{node} .")?;
            writeln!(text, "_:{name}{node} <http://e/next> _:{name}{} .", (node + 1) % count)?;
        }
    }
    Ok(parse(&text)?)
}

/// Two nodes that look alike, each of which points to so many others. Those are equal, and what `rest` adds for each one hangs
/// from it. In `rest`, `NODE` stands for the node, `NUMBER` for its number and `HUB` for the node that points to it.
fn stars(count: usize, rest: &str) -> anyhow::Result<Document> {
    let mut text = String::new();
    for name in ["a", "b"] {
        for number in 0..count {
            let node = format!("_:{name}{number}");
            writeln!(text, "_:{name} <http://example.com/all> {node} .")?;
            text.push_str(
                &rest
                    .replace("NODE", &node)
                    .replace("HUB", &format!("_:{name}"))
                    .replace("NUMBER", &number.to_string()),
            );
        }
    }
    Ok(parse(&text)?)
}

/// A value of each node that a node of its own holds, which makes the nodes of a star look alike without being equal.
const OWN_VALUES: &str = "NODE <http://example.com/state> NODEx .\nNODEx <http://example.com/value> \"NUMBER\" .\n";

/// A list with these statements about its cells, in which `CELL` stands for the cell and `NUMBER` for its number.
fn list(count: usize, cell: &str) -> anyhow::Result<Document> {
    let rest = "http://www.w3.org/1999/02/22-rdf-syntax-ns#rest";
    let mut text = "<http://example.com/road> <http://example.com/line> _:c0 .\n".to_owned();
    for number in 0..count {
        let node = format!("_:c{number}");
        writeln!(text, "{node} <{rest}> _:c{} .", number + 1)?;
        text.push_str(&cell.replace("CELL", &node).replace("NUMBER", &number.to_string()));
    }
    Ok(parse(&text)?)
}

#[test]
fn a_ring_of_100_000_nodes_ends_with_an_error_on_a_small_stack() {
    // One way around the ring takes a million steps, and there are 100,000 of them.
    let document = ring(100_000).unwrap();
    let canonicalization = move || refusal(&document, 2_000_000);
    let run = thread::Builder::new().stack_size(512 * 1024).spawn(canonicalization).unwrap();
    assert_eq!(run.join().unwrap(), Some(CanonErrorKind::BudgetExceeded));
}

#[test]
fn a_deep_dataset_is_canonicalized_on_a_small_stack() {
    let document = ring(300).unwrap();
    let canonicalization = move || canonicalize(&document).map(|canonical| canonical.as_str().lines().count());
    let run = thread::Builder::new().stack_size(64 * 1024).spawn(canonicalization).unwrap();
    assert_eq!(run.join().unwrap(), Ok(300));
}

#[test]
fn neighbours_that_have_an_identifier_are_not_put_into_every_order() {
    for count in [11, 12, 30] {
        let first = rings_with_hubs(count, ["a", "b"]).unwrap();
        let second = rings_with_hubs(count, ["y", "x"]).unwrap();
        let options = Options::new().budget(20_000);
        let form = options.canonicalize(&first).unwrap().into_string();
        assert_eq!(form, options.canonicalize(&second).unwrap().as_str(), "{count}");
    }
}

#[test]
fn orders_of_nodes_without_an_identifier_count_as_steps() {
    assert_eq!(refusal(&stars(5, OWN_VALUES).unwrap(), 100_000), None);
    for count in [9, 12, 30, 300] {
        assert_eq!(
            refusal(&stars(count, OWN_VALUES).unwrap(), 100_000),
            Some(CanonErrorKind::BudgetExceeded),
            "{count}"
        );
    }
    assert_eq!(
        refusal(&rings_with_hubs(300, ["a", "b"]).unwrap(), 100_000),
        Some(CanonErrorKind::BudgetExceeded)
    );
}

#[test]
fn equal_nodes_that_hang_from_one_node_are_not_put_into_every_order() {
    let nested = "NODE <http://example.com/state> NODEx .\nNODEx <http://example.com/value> \"free\" .\n";
    let one_differs = "_:a0 <http://example.com/value> \"taken\" .\n";
    let in_a_graph = "NODE <http://example.com/of> HUB <http://example.com/g> .\n";
    for rest in ["", nested, one_differs, in_a_graph] {
        for count in [9, 30, 300] {
            assert_eq!(refusal(&stars(count, rest).unwrap(), 100_000), None, "{count} with {rest:?}");
        }
    }
}

#[test]
fn every_two_nodes_of_a_clique_are_put_into_every_order() {
    let mut text = String::new();
    for one in 0..10 {
        for other in (0..10).filter(|other| *other != one) {
            writeln!(text, "_:n{one} <http://example.com/p> _:n{other} .").unwrap();
        }
    }
    assert_eq!(refusal(&parse(&text).unwrap(), 1_000_000), Some(CanonErrorKind::BudgetExceeded));
}

/// The steps of a list grow with the square of its length. The numbers are close to what is needed, so that a change of the
/// longest list that the default budget allows is noticed.
#[test]
fn a_list_takes_steps_with_the_square_of_its_length() {
    let value = "CELL <http://example.com/first> \"0\" .\n";
    let object = "CELL <http://example.com/first> CELLx .\nCELLx <http://example.com/state> \"free\" .\n";
    let point = "CELL <http://example.com/first> CELLx .\nCELLx <http://example.com/x> \"NUMBER\" .\n";
    for (cell, steps_for_one_pair) in [(value, 17), (object, 33), (point, 23)] {
        for count in [100, 200] {
            let document = list(count, cell).unwrap();
            let steps = (count * count / 2 * steps_for_one_pair + 1_000) as u64;
            assert_eq!(refusal(&document, steps), None, "{count} with {cell:?}");
            assert_eq!(refusal(&document, steps / 2), Some(CanonErrorKind::BudgetExceeded), "{count} with {cell:?}");
        }
    }
}

/// The hashes that are kept and the ones that make room for others decide these numbers. They belong to this version of the
/// algorithm and have to be the same on every platform.
#[test]
fn a_list_takes_the_same_steps_on_every_platform() {
    for (count, steps) in [(20, 3_149), (100, 79_998)] {
        let document = list(count, "CELL <http://example.com/first> \"0\" .\n").unwrap();
        assert_eq!(refusal(&document, steps), None, "{count}");
        assert_eq!(refusal(&document, steps - 1), Some(CanonErrorKind::BudgetExceeded), "{count}");
    }
}

#[test]
fn the_error_has_the_budget_that_ran_out() {
    let document = ring(300).unwrap();
    let error = Options::new().budget(1_234).canonicalize(&document).unwrap_err();
    assert_eq!(
        (error.kind(), error.budget(), error.term()),
        (CanonErrorKind::BudgetExceeded, Some(1_234), None)
    );
    assert!(error.to_string().contains(" 1234 steps"), "{error}");
    let steps = error.budget().unwrap() * 1_000;
    assert_eq!(refusal(&document, steps), None);
}

#[test]
fn hashing_a_long_predicate_again_and_again_takes_steps() {
    let square = |predicate: &str| {
        let lines = [(0, 1), (1, 2), (2, 3), (3, 0)].map(|(one, next)| format!("_:n{one} <http://example.com/{predicate}> _:n{next} .\n"));
        parse(&lines.concat()).unwrap()
    };
    assert_eq!(refusal(&square("p"), 1_000), None);
    assert_eq!(refusal(&square(&"p".repeat(10_000)), 1_000), Some(CanonErrorKind::BudgetExceeded));
}

#[test]
fn only_blank_nodes_need_a_budget() {
    let ground = parse("<http://example.com/a> <http://example.com/p> \"b\" <http://example.com/g> .").unwrap();
    assert_eq!(refusal(&ground, 0), None);
    let alone = parse("_:a <http://example.com/p> \"b\" .").unwrap();
    assert_eq!(refusal(&alone, 0), Some(CanonErrorKind::BudgetExceeded));
}

#[test]
fn without_a_budget_nothing_is_given_up() {
    let document = stars(6, OWN_VALUES).unwrap();
    assert_eq!(refusal(&document, 10_000), Some(CanonErrorKind::BudgetExceeded));
    let canonical = Options::new().budget(10_000).unbounded().canonicalize(&document).unwrap();
    assert_eq!(canonical.as_str(), canonicalize(&document).unwrap().as_str());
}
