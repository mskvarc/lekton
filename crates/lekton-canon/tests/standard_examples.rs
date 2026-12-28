//! The examples of RDFC-1.0, and datasets for which it leaves a choice.

use lekton_canon::{HashAlgorithm, Options, canonicalize};
use lekton_nquads::parse;
use std::fmt::Write;

/// The canonical form of a text.
fn form(text: &str) -> anyhow::Result<String> {
    Ok(canonicalize(&parse(text)?)?.into_string())
}

/// Checks the canonical label of each blank node.
fn assert_labels(text: &str, expected: &[(&str, &str)]) -> anyhow::Result<()> {
    let document = parse(text)?;
    let canonical = canonicalize(&document)?;
    for (label, canonical_label) in expected {
        let blank = document.blank_scope().get(label);
        assert_eq!(blank.and_then(|blank| canonical.label(blank)), Some(*canonical_label), "{label}");
    }
    assert_eq!(canonical.labels().count(), expected.len());
    Ok(())
}

/// Section 4.4.2, example 2, and section 5, example 8.
#[test]
fn unique_hashes() -> anyhow::Result<()> {
    let text = "<http://example.com/#p> <http://example.com/#q> _:e0 .\n\
                <http://example.com/#p> <http://example.com/#r> _:e1 .\n\
                _:e0 <http://example.com/#s> <http://example.com/#u> .\n\
                _:e1 <http://example.com/#t> <http://example.com/#u> .\n";
    assert_labels(text, &[("e0", "c14n0"), ("e1", "c14n1")])?;
    assert_eq!(form(text)?, text.replace("_:e", "_:c14n"));
    Ok(())
}

/// Section 4.4.2, example 3, table 9.
#[test]
fn shared_hashes() -> anyhow::Result<()> {
    let text = "<http://example.com/#p> <http://example.com/#q> _:e0 .\n\
                <http://example.com/#p> <http://example.com/#q> _:e1 .\n\
                _:e0 <http://example.com/#p> _:e2 .\n\
                _:e1 <http://example.com/#p> _:e3 .\n\
                _:e2 <http://example.com/#r> _:e3 .\n";
    assert_labels(text, &[("e0", "c14n3"), ("e1", "c14n2"), ("e2", "c14n0"), ("e3", "c14n1")])
}

/// Section 9.1. The two pairs of nodes can change places.
#[test]
fn duplicate_paths() -> anyhow::Result<()> {
    let text = "_:e0 <http://example.com/#p1> _:e1 .\n\
                _:e1 <http://example.com/#p2> \"Foo\" .\n\
                _:e2 <http://example.com/#p1> _:e3 .\n\
                _:e3 <http://example.com/#p2> \"Foo\" .\n";
    assert_eq!(form(text)?, text.replace("_:e", "_:c14n"));
    Ok(())
}

/// Section 9.3, example 10.
#[test]
fn a_graph_named_by_a_blank_node() -> anyhow::Result<()> {
    let text = "_:e0 <http://example.com/#p1> _:e1 .\n\
                _:e1 <http://example.com/#p2> \"Foo\" .\n\
                _:e1 <http://example.com/#p3> _:g0 .\n\
                _:e0 <http://example.com/#p1> _:e1 _:g0 .\n\
                _:e1 <http://example.com/#p2> \"Bar\" _:g0 .\n";
    assert_labels(text, &[("e0", "c14n0"), ("e1", "c14n1"), ("g0", "c14n2")])
}

/// Every order of some lines.
fn orders(lines: &[&str]) -> Vec<Vec<String>> {
    let Some((first, rest)) = lines.split_first() else {
        return vec![vec![]];
    };
    let insert = |order: Vec<String>| {
        (0..lines.len()).map(move |place| {
            let mut order = order.clone();
            order.insert(place, format!("{first} .\n"));
            order
        })
    };
    orders(rest).into_iter().flat_map(insert).collect()
}

/// Datasets in which two nodes have equal hashes and are not interchangeable, each with the SHA-256 and the SHA-384 hash of
/// its canonical form. The specification takes such nodes in any order (section 4.4.3, step 5.3, and section 4.8.3, step
/// 5.4), so it allows two forms.
const TIES: [(&[&str], &str, &str); 5] = [
    // Each object is once in the named graph and once in the default graph.
    (
        &[
            "_:a <http://example.com/p> _:x",
            "_:a <http://example.com/p> _:y <http://example.com/g>",
            "_:b <http://example.com/p> _:y",
            "_:b <http://example.com/p> _:x <http://example.com/g>",
        ],
        "c1bd324e111ca0849b69730735e8f1e5c019a2f70d79e811264624a00e969023",
        "f013b1f480fc28a62a24c253973d1141771786c764877d84281b29633c559ea96a8697b857e35cc0e2e86f5c8cc92bbb",
    ),
    (
        &["_:a <x:p> _:x", "_:a <x:p> _:y <x:g>", "_:b <x:p> _:y", "_:b <x:p> _:x <x:g>"],
        "2b6fb12a7f706836aec690521b0dc89c77b1fe5bcdef4a1c4124bc771d87b43e",
        "7bf0b5b0943ed7be47733c81f129da372b485855a6f533a6f81c8dc12a8becf081a70893776d61c9dedeeafe46300058",
    ),
    (
        &["_:a <x:p> _:x", "_:a <x:p> _:y _:g", "_:b <x:p> _:y", "_:b <x:p> _:x _:g"],
        "bc30701b6a79bd27a91c28f7b6dd8b93bbd34e6996de288788c9c8974d80f6fd",
        "ce1e1c44a43534c6c557e76d27c35cbec197aac3b0e4b15295da91522468d909ba5e4815b1f9872006c31fe70774d2c3",
    ),
    // The roles of the object and the graph name are exchanged between the first two.
    (
        &["_:a <x:p> _:b _:c", "_:b <x:p> _:a _:d", "_:c <x:p> _:d"],
        "93d2284e1ce1dbe7b1b0dffa94b101006ebf49723a225c4ca0574e9fcbb0e8f2",
        "17c14448d1da84c4db02095b3fb824e79cb4c15bb9f88b7efa232e33e8ba27a9290b066b590d6606812f1109e175956f",
    ),
    // The equal nodes are met on the way from another one.
    (
        &[
            "_:x <x:p> _:c <x:h>",
            "_:d <x:p> _:c",
            "_:a <x:p> _:x",
            "_:a <x:p> _:y <x:h>",
            "_:b <x:p> _:x <x:h>",
            "_:b <x:p> _:y",
        ],
        "f64390e43dabda5bfe3637d7c0e12c59a05d364c4135d7702f1a7da6943b63ee",
        "b9c7d11fca965e97c2e0b5b5bcb02b5bdba5156a6caf16b1669808b085d10260d447d882f79fb37cd692e3ac293883ae",
    ),
];

#[test]
fn a_dataset_with_named_graphs_has_one_form_however_it_is_written() -> anyhow::Result<()> {
    for (lines, sha_256, sha_384) in TIES {
        for (algorithm, expected) in [(HashAlgorithm::Sha256, sha_256), (HashAlgorithm::Sha384, sha_384)] {
            let options = Options::new().hash_algorithm(algorithm);
            for order in orders(lines) {
                let canonical = options.canonicalize(&parse(&order.concat())?)?;
                assert_eq!(canonical.hash().to_string(), expected, "{lines:?}");
            }
        }
    }
    Ok(())
}

/// The eight corners of a cube, where each corner of one kind points to its three neighbours, one of them in a named graph.
/// `turned` corners name another one than the rest.
fn cube(name: &str, turned: &[usize]) -> anyhow::Result<String> {
    let mut text = String::new();
    for corner in [0_usize, 3, 5, 6] {
        let named = usize::from(turned.contains(&corner));
        for axis in 0..3 {
            let graph = if axis == named { " <x:g>" } else { "" };
            writeln!(text, "_:{name}{corner} <x:p> _:{name}{}{graph} .", corner ^ (1 << axis))?;
        }
    }
    Ok(text)
}

/// Two cubes that differ only in what is in the named graph. No hash of the algorithm sees that, so the choice decides which
/// one comes first (section 4.4.3, step 5.3).
#[test]
fn the_choice_between_separate_parts_with_equal_hashes_is_the_same_in_every_order() -> anyhow::Result<()> {
    for (algorithm, expected) in [
        (HashAlgorithm::Sha256, "bb40ef8c68e378a4e790373fb162e9f56951deee19307d78fb525584125770df"),
        (
            HashAlgorithm::Sha384,
            "c81acf195d87a8f83a5decfd16ef0da58e690a55221bd599899147a9f2405ed641a32883f978715f544ff4af1fd80710",
        ),
    ] {
        for text in [cube("a", &[])? + &cube("b", &[5, 6])?, cube("a", &[5, 6])? + &cube("b", &[])?] {
            let canonical = Options::new().hash_algorithm(algorithm).canonicalize(&parse(&text)?)?;
            assert_eq!(canonical.hash().to_string(), expected);
        }
    }
    Ok(())
}

/// The first of the datasets above, with the choice that this library makes by one more hash.
#[test]
fn the_choice_between_equal_hashes_is_the_documented_one() -> anyhow::Result<()> {
    let (lines, _, _) = TIES[0];
    let expected = "_:c14n1 <http://example.com/p> _:c14n0 .\n\
                    _:c14n1 <http://example.com/p> _:c14n3 <http://example.com/g> .\n\
                    _:c14n2 <http://example.com/p> _:c14n0 <http://example.com/g> .\n\
                    _:c14n2 <http://example.com/p> _:c14n3 .\n";
    assert_eq!(form(&format!("{} .\n", lines.join(" .\n")))?, expected);
    Ok(())
}
