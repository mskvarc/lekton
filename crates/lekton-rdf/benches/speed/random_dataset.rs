//! A dataset of 200,000 random quads over 50,000 subjects, 50 predicates, 100,000 objects and 10 graphs.

use crate::pseudorandom::Generator;
use anyhow::Context;
use core::iter;
use lekton_rdf::{Dictionary, GraphName, Quad, TermId, vocab};

/// The quads and what they are made of.
pub(crate) struct RandomQuads {
    /// The quads in no order.
    pub(crate) quads: Vec<Quad>,
    /// The subjects.
    pub(crate) subjects: Vec<TermId>,
    /// The predicates.
    pub(crate) predicates: Vec<TermId>,
}

/// Makes the quads.
pub(crate) fn random_quads() -> anyhow::Result<RandomQuads> {
    let mut dictionary = Dictionary::new();
    let subjects = (0..50_000)
        .map(|number| dictionary.iri(&format!("http://example.com/subject/{number}")))
        .collect::<Result<Vec<_>, _>>()?;
    let predicates = (0..50)
        .map(|number| dictionary.iri(&format!("http://example.com/predicate/{number}")))
        .collect::<Result<Vec<_>, _>>()?;
    let objects = (0..100_000)
        .map(|number: u32| dictionary.literal(&number.to_string(), vocab::xsd::INTEGER))
        .collect::<Result<Vec<_>, _>>()?;
    let names = subjects.iter().copied().map(GraphName::Named);
    let graphs: Vec<GraphName> = iter::once(GraphName::Default).chain(names).take(10).collect();
    let mut random = Generator::new();
    let quads = (0..200_000).map(|_| {
        let subject = random.pick(&subjects).context("no subject")?;
        let predicate = random.pick(&predicates).context("no predicate")?;
        let object = random.pick(&objects).context("no object")?;
        let graph = random.pick(&graphs).context("no graph")?;
        Ok(Quad::new(subject, predicate, object, graph)?)
    });
    let quads = quads.collect::<anyhow::Result<_>>()?;
    Ok(RandomQuads { quads, subjects, predicates })
}
