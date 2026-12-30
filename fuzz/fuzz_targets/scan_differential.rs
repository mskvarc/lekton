//! Compares every scanning back end that the target has with the scalar reference, over every byte set.
#![no_main]

use lekton_scan::fuzzing::check_back_ends;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    // From several starts, so that one input meets several alignments and lengths.
    for start in 0..bytes.len().min(32) {
        check_back_ends(bytes.get(start..).unwrap_or_default());
    }
    check_back_ends(bytes);
});
