//! Copies of a dataset in which only what must not matter is different.

use lekton_rdf::{Document, TermId};
use std::collections::BTreeMap;

/// The N-Quads text of a document that was read from a text, with the lines in the opposite order and with labels that sort the
/// other way round.
#[must_use]
pub fn scrambled(document: &Document) -> String {
    let scope = document.blank_scope();
    let labels: BTreeMap<TermId, String> = scope
        .iter()
        .enumerate()
        .map(|(number, (node, _))| (node, format!("x{:07}", scope.len() - number)))
        .collect();
    let lines = document
        .iter()
        .map(|quad| format!("{}\n", quad.display_with(document, |node| labels.get(&node))));
    let mut lines: Vec<String> = lines.collect();
    lines.reverse();
    lines.concat()
}

#[cfg(test)]
mod tests {
    use crate::relabelling::scrambled;
    use lekton_nquads::parse;

    #[test]
    fn labels_and_lines_change_their_order() {
        let document = parse("_:a <b:p> _:b .\n_:b <b:p> \"_:a\" _:c .\n").unwrap();
        assert_eq!(scrambled(&document), "_:x0000002 <b:p> \"_:a\" _:x0000001 .\n_:x0000003 <b:p> _:x0000002 .\n");
    }
}
