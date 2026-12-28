//! The hashes of made datasets, on which at least two implementations of RDFC-1.0 in other languages agree.
#![cfg(all(feature = "canon", feature = "nquads"))]

use anyhow::Context;
use lekton::{canon, nquads::parse};
use lekton_oracles::{relabelling::scrambled, suite};
use std::fs;

#[test]
fn every_dataset_has_the_hash_that_other_implementations_give() -> anyhow::Result<()> {
    let text = fs::read_to_string(suite::root().join("canonical-hashes/datasets.nq"))?;
    let mut count = 0;
    for dataset in text.split("# ").skip(1) {
        let (head, lines) = dataset.split_once('\n').context("a dataset has a line with its hash and its name")?;
        let (hash, name) = head.split_once(' ').context("a dataset has a name")?;
        let document = parse(lines)?;
        assert_eq!(canon::canonicalize(&document)?.hash().to_string(), hash, "{name}");
        assert_eq!(
            canon::canonicalize(&parse(&scrambled(&document))?)?.hash().to_string(),
            hash,
            "{name}, relabelled"
        );
        count += 1;
    }
    assert_eq!(count, 1_243);
    Ok(())
}
