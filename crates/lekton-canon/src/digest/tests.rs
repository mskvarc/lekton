//! The hash functions, held to published digests.

use crate::{HashAlgorithm, digest::Hasher};
use alloc::{format, string::ToString, vec::Vec};

/// The outputs for the message `abc`, from the examples that NIST gives with FIPS 180-4.
const EXAMPLES: [(HashAlgorithm, &str); 3] = [
    (HashAlgorithm::Sha256, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
    (
        HashAlgorithm::Sha384,
        "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7",
    ),
    (
        HashAlgorithm::Sha512,
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
    ),
];

#[test]
fn each_function_gives_the_published_output() {
    for (algorithm, expected) in EXAMPLES {
        let mut hasher = Hasher::new(algorithm);
        hasher.update("a");
        hasher.update("bc");
        let digest = hasher.finish();
        assert_eq!(digest.to_string(), expected);
        assert_eq!(digest.algorithm(), algorithm);
        assert_eq!(digest.as_bytes().len() * 2, expected.len());
    }
}

#[test]
fn digests_are_in_the_order_of_their_digits() {
    for (algorithm, _) in EXAMPLES {
        let digests: Vec<_> = (0..200)
            .map(|number| {
                let mut hasher = Hasher::new(algorithm);
                hasher.update(format!("{number}"));
                hasher.finish()
            })
            .collect();
        for one in &digests {
            for other in &digests {
                assert_eq!(one.cmp(other), one.to_string().cmp(&other.to_string()));
            }
        }
    }
}
