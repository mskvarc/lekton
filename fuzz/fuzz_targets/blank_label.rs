//! Compares the rule for blank node labels with a plain reading of `BLANK_NODE_LABEL`.
#![no_main]

use lekton_scan::fuzzing::check_blank_node_label;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    check_blank_node_label(text);
});
