//! How do I replace the data of one source and keep the rest?
//!
//! You need this when you collect data from several places and one of them has a new version. Keep each source in a named
//! graph of its own. To update it, remove everything in its graph and merge the new version.
//!
//! Don't merge without removing first. The offer is a blank node, and a blank node of a new file is always a new node. So
//! the old offer stays, and the shop then has two prices.
//!
//! Removed statements leave their terms behind. If you update often, call `compact` now and then. It returns a new document,
//! whose ids are different from the old ones.

use lekton::{
    nquads,
    rdf::{Document, Pattern},
};
use std::error::Error;

/// What two shops say today. The graph is the address of the shop.
const TODAY: &str = r#"
_:b0 <https://schema.org/price> "19.90" <http://shop-a.example/> .
_:b1 <https://schema.org/price> "17.50" <http://shop-b.example/> .
"#;

/// What the first shop says tomorrow.
const TOMORROW: &str = r#"
_:b0 <https://schema.org/price> "14.90" <http://shop-a.example/> .
"#;

/// Replaces the graph `source` with the one in `new`.
fn update(all: &mut Document, source: &str, new: &Document) -> Result<(), Box<dyn Error>> {
    if let Some(graph) = all.get_iri(source) {
        all.remove_matching(Pattern::ANY.graph(graph));
    }
    all.merge(new)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut offers = nquads::parse(TODAY)?;
    let new = nquads::parse(TOMORROW)?;

    let mut only_merged = offers.clone();
    only_merged.merge(&new)?;
    assert_eq!(only_merged.len(), 3);

    update(&mut offers, "http://shop-a.example/", &new)?;
    assert_eq!(offers.len(), 2);
    assert!(offers.to_string().contains("\"14.90\""));
    assert!(!offers.to_string().contains("\"19.90\""));

    // The old price is still in the dictionary until the document is compacted.
    assert!(offers.get_string("19.90").is_some());
    let (offers, _) = offers.compact()?;
    assert!(offers.get_string("19.90").is_none());
    print!("{offers}");
    Ok(())
}
