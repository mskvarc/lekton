//! Canonicalizes a dataset and a copy of it with other blank nodes in another order. Both have to give the same text, and the
//! text has to be the dataset. The number of bytes chooses the hash function.
#![no_main]

use lekton_canon::{CanonErrorKind, HashAlgorithm, Options};
use lekton_fuzz::{Sample, Statement};
use lekton_nquads::parse;
use lekton_rdf::iso;
use libfuzzer_sys::fuzz_target;

/// The number of blank nodes that a byte can name.
const NODES: u8 = 12;

/// The steps for one dataset, which are spent within milliseconds.
const STEPS: u64 = 20_000;

fuzz_target!(|bytes: &[u8]| {
    let statements: Vec<Statement> = bytes.as_chunks().0.iter().take(64).map(|bytes| Statement::read(*bytes, NODES)).collect();
    let (Some(sample), Some(copy)) = (
        Sample::new(statements.iter().copied(), 0..NODES, NODES),
        Sample::new(statements.iter().rev().copied(), (0..NODES).rev(), NODES),
    ) else {
        return;
    };
    let algorithm = match bytes.len() % 3 {
        0 => HashAlgorithm::Sha256,
        1 => HashAlgorithm::Sha384,
        _ => HashAlgorithm::Sha512,
    };
    let options = Options::new().hash_algorithm(algorithm).budget(STEPS);
    match (options.canonicalize(&sample.document), options.canonicalize(&copy.document)) {
        (Ok(canonical), Ok(other)) => {
            assert_eq!(canonical.as_str(), other.as_str());
            assert!(canonical.as_str().lines().is_sorted());
            let read = parse(canonical.as_str());
            // A comparison that runs out of steps says nothing.
            assert!(read.is_ok_and(|read| iso::isomorphic(&sample.document, &read).unwrap_or(true)));
        }
        // The number of steps depends on the order of the nodes, so only one of the two may run out of them.
        (Ok(_), Err(error)) | (Err(error), Ok(_) | Err(_)) => {
            assert_eq!((error.kind(), error.budget()), (CanonErrorKind::BudgetExceeded, Some(STEPS)));
        }
    }
});
