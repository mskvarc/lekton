//! Reads many small datasets whose terms live in one dictionary, and asks all of them the same question.
//!
//! ```text
//! dataset 0: "21.5"^^<http://www.w3.org/2001/XMLSchema#decimal>
//! dataset 1: "19.0"^^<http://www.w3.org/2001/XMLSchema#decimal>
//! ```

use lekton::{
    nquads,
    rdf::{Dictionary, Pattern},
};

/// Two texts that use the same label for different readings.
const READINGS: [&str; 2] = [
    "_:reading <http://example.com/temperature> \"21.5\"^^<http://www.w3.org/2001/XMLSchema#decimal> .",
    "_:reading <http://example.com/temperature> \"19.0\"^^<http://www.w3.org/2001/XMLSchema#decimal> .",
];

fn main() -> anyhow::Result<()> {
    let mut dictionary = Dictionary::new();
    let temperature = dictionary.iri("http://example.com/temperature")?;

    let mut datasets = Vec::new();
    for text in READINGS {
        datasets.push(nquads::parse_into(text, &mut dictionary)?);
    }

    for (number, dataset) in datasets.iter().enumerate() {
        for value in dataset.objects(Pattern::ANY.predicate(temperature)) {
            println!("dataset {number}: {}", value.display(&dictionary));
        }
    }
    Ok(())
}
