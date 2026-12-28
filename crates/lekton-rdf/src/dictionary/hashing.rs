//! The hash of the lookup tables.

use core::{fmt, hash::Hasher};
use foldhash::{SharedSeed, fast::FoldHasher};
#[cfg(feature = "std")]
use std::hash::{BuildHasher, RandomState};

/// The seeds under which one dictionary or one scope hashes its keys.
///
/// Nothing outside the tables depends on a hash, neither an id nor the order of anything.
#[derive(Clone)]
pub(crate) struct Hashing {
    /// The seeds that are mixed with each key.
    keys: SharedSeed,
    /// The state that each hash starts from.
    start: u64,
}

impl Hashing {
    /// Seeds derived from two numbers.
    pub(crate) const fn seeded(keys: u64, start: u64) -> Hashing {
        Hashing {
            keys: SharedSeed::from_u64(keys),
            start,
        }
    }

    /// A number that the keys alone decide, and the start.
    #[cfg(all(test, feature = "std"))]
    pub(crate) fn seeds(&self) -> (u64, u64) {
        let mut hasher = FoldHasher::with_seed(1, &self.keys);
        hasher.write(b"http://example.com/");
        (hasher.finish(), self.start)
    }

    /// The hash of a text, or of its absence.
    pub(crate) fn text(&self, text: Option<&str>) -> u64 {
        let mut hasher = FoldHasher::with_seed(self.start, &self.keys);
        if let Some(text) = text {
            hasher.write(text.as_bytes());
        }
        hasher.finish()
    }

    /// The hash of a text with a number, or of their absence.
    pub(crate) fn numbered_text(&self, entry: Option<(&str, u32)>) -> u64 {
        let mut hasher = FoldHasher::with_seed(self.start, &self.keys);
        if let Some((text, number)) = entry {
            hasher.write_u32(number);
            hasher.write(text.as_bytes());
        }
        hasher.finish()
    }
}

/// Seeds from the randomness of the operating system, so that keys prepared in advance do not collide. On a target without
/// any, the standard library makes them of memory addresses, which can be guessed.
#[cfg(feature = "std")]
impl Default for Hashing {
    fn default() -> Hashing {
        let random = RandomState::new();
        Hashing::seeded(random.hash_one(0_u8), random.hash_one(1_u8))
    }
}

/// Fixed seeds, because `core` has no source of randomness.
#[cfg(not(feature = "std"))]
impl Default for Hashing {
    fn default() -> Hashing {
        Hashing::seeded(0x243F_6A88_85A3_08D3, 0x1319_8A2E_0370_7344)
    }
}

// A derive would print the seeds, and whoever knows them can make keys collide.
impl fmt::Debug for Hashing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Hashing").finish_non_exhaustive()
    }
}
