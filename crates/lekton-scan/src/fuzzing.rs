//! Not part of the API. The checks that the fuzz targets run on the private kernels, under `--cfg lekton_fuzzing`.

use crate::{comparison::every_set, find_blank_node_label_end, label::reference};

/// Checks that every back end that the target has finds in `bytes` what the scalar reference finds, over every byte set.
///
/// # Panics
///
/// When a back end disagrees with the reference.
///
/// # Examples
///
/// ```
/// lekton_scan::fuzzing::check_back_ends(b"<http://example.com/s>");
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn check_back_ends(bytes: &[u8]) {
    for comparison in every_set() {
        comparison.assert_agrees(bytes);
    }
}

/// Checks that the search for a blank node label finds in `text` what the plain reading of the production finds.
///
/// # Panics
///
/// When the two disagree.
///
/// # Examples
///
/// ```
/// lekton_scan::fuzzing::check_blank_node_label("b0.1.");
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn check_blank_node_label(text: &str) {
    assert_eq!(find_blank_node_label_end(text), reference::end(text), "the label at the start of {text:?}");
}
