//! `lekton` as the RDF side of a JSON-LD processor.
#![cfg(all(feature = "canon", feature = "nquads"))]

mod conversion;
mod entities;
mod to_rdf;
