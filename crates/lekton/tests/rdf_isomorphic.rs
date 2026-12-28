//! Isomorphism in `lekton-rdf`, held to the test graphs of `rdf-isomorphic`.
#![cfg(feature = "nquads")]

use lekton::{
    nquads::parse,
    rdf::{Document, iso},
};
use lekton_oracles::suite;
use std::{fs, path::Path};

/// The two documents of a case, which are the two files of its folder.
fn documents(case: &Path) -> anyhow::Result<[Document; 2]> {
    let mut files = fs::read_dir(case)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    files.sort_unstable();
    let [first, second] = files.as_slice() else {
        anyhow::bail!("{} does not hold two files", case.display())
    };
    Ok([parse(&fs::read_to_string(first)?)?, parse(&fs::read_to_string(second)?)?])
}

#[test]
fn every_case_gets_its_verdict() -> anyhow::Result<()> {
    for (folder, expected, count) in [("isomorphic", true, 9), ("non_isomorphic", false, 7)] {
        let mut cases = 0;
        for entry in fs::read_dir(suite::root().join("rdf-isomorphic").join(folder))? {
            let case = entry?.path();
            let [first, second] = documents(&case)?;
            assert_eq!(iso::isomorphic(&first, &second)?, expected, "{}", case.display());
            assert_eq!(iso::isomorphic(&second, &first)?, expected, "{}", case.display());
            cases += 1;
        }
        assert_eq!(cases, count, "{folder}");
    }
    Ok(())
}
