//! Which hashes are kept.

use crate::{
    HashAlgorithm,
    canonicalization::memo::{Key, Memo},
    digest::{Digest, Hasher},
};
use alloc::string::ToString;

/// The hash of a number.
fn digest(number: usize) -> Digest {
    let mut hasher = Hasher::new(HashAlgorithm::Sha256);
    hasher.update(number.to_string());
    hasher.finish()
}

#[test]
fn a_hash_is_given_for_its_own_key_or_not_at_all() {
    let key = |number: usize| Key([number as u64 % 7, 0, number as u64]);
    for room in [0, 1, 100] {
        let mut memo = Memo::new(room);
        for number in 0..1_000 {
            memo.put(key(number), digest(number));
            assert_eq!(memo.get(key(number)), Some(digest(number)));
        }
        let kept = (0..1_000).filter_map(|number| Some((number, memo.get(key(number))?)));
        assert!(kept.clone().all(|(number, found)| found == digest(number)));
        assert!((1..=128).contains(&kept.count()));
    }
}

#[test]
fn a_key_has_the_same_place_on_every_platform() {
    // The products pass 32 bits, and so does the first number of the last key.
    for (key, spread) in [
        (Key([1, 2, 3]), 63_426),
        (Key([7, 0, 5]), 11_834),
        (Key([u64::from(u32::MAX) + 1, 0, 0]), 20_553),
    ] {
        assert_eq!(key.spread(), spread, "{key:?}");
    }
}

/// A dataset with few relations has keys that differ only in small numbers.
#[test]
fn keys_that_differ_little_have_places_of_their_own() {
    let keys = (0..2_u64).flat_map(|relation| (0..3).flat_map(move |sort| (0..64).map(move |number| Key([relation, sort, number]))));
    let mut memo = Memo::new(4 * 384);
    for key in keys.clone() {
        memo.put(key, digest(0));
    }
    let kept = keys.filter(|key| memo.get(*key).is_some()).count();
    assert!(kept > 300, "{kept} of 384");
}
