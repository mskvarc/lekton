//! The comparison of reading in parts with reading at once, for the tests and the fuzz target.

use crate::{Options, ParseError, Statements, Syntax, cursor::Cursor, parts::read_parts};
use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
    vec::Vec,
};
use lekton_rdf::{BlankScope, Dictionary, Quad, TermError, TermId};

/// What reading a text leaves behind.
///
/// Every dictionary has ids of its own, so terms are given as text. The text of a blank node is the number it has in the
/// dictionary.
#[derive(PartialEq, Debug)]
pub(crate) struct Outcome {
    /// The quads, or the mistake.
    quads: Result<Vec<String>, ParseError>,
    /// The number of terms.
    terms: usize,
    /// The nodes with their labels.
    labels: Vec<(String, String)>,
    /// Each quad before the mistake, with the terms that the dictionary has.
    lines: Vec<String>,
    /// The terms of these quads in the order of their ids.
    order: Vec<String>,
}

impl Outcome {
    /// Reads a text into a dictionary that has terms already, in at most `count` parts or, for `None`, in one piece.
    pub(crate) fn of(text: &str, syntax: Syntax, count: Option<usize>) -> Result<Outcome, TermError> {
        let (mut dictionary, mut labels) = (Dictionary::new(), BlankScope::new());
        dictionary.iri("http://e.x/before")?;
        dictionary.fresh_blank()?;
        let options = Options::new().syntax(syntax);
        let quads = match count {
            Some(count) => read_parts(text, syntax, count, &mut dictionary, &mut labels),
            None => Statements::read_all(Cursor::new(text), syntax, &mut dictionary, &mut labels),
        };
        let terms = dictionary.len();
        let known_labels = labels.clone();
        // Every term that belongs to a text up to its mistake is there, so reading it again only looks the terms up.
        let again = options.statements_in(text, &mut dictionary, &mut labels);
        let known: Vec<Quad> = again.map_while(Result::ok).map(|statement| statement.quad()).collect();
        let ids: BTreeSet<TermId> = known.iter().flat_map(|quad| quad.terms()).collect();
        let write = |term: TermId| term.display(&dictionary).to_string();
        let write_all = |quads: Vec<Quad>| quads.iter().map(|quad| quad.display(&dictionary).to_string()).collect();
        Ok(Outcome {
            quads: quads.map(write_all),
            terms,
            labels: known_labels.iter().map(|(node, label)| (write(node), label.to_string())).collect(),
            lines: write_all(known),
            order: ids.into_iter().map(write).collect(),
        })
    }
}
