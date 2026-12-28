//! The vocabularies and their terms.

mod rdf;
mod rdfs;
mod xsd;

use crate::vocabulary::{rdf::RDF, rdfs::RDFS, xsd::XSD};

/// Every vocabulary, in the order of the modules that hold them.
pub(crate) static VOCABULARIES: [&Vocabulary; 3] = [&RDF, &RDFS, &XSD];

/// A set of IRIs with one namespace.
pub(crate) struct Vocabulary {
    /// What the vocabulary is, as the start of a sentence.
    pub(crate) title: &'static str,
    /// The prefix that the terms are usually written with, which also names the module.
    pub(crate) prefix: &'static str,
    /// The text that every IRI of the vocabulary starts with.
    pub(crate) namespace: &'static str,
    /// The body of the doc test that shows the module in use.
    pub(crate) example: &'static str,
    /// The terms, in the order in which the module lists them.
    pub(crate) terms: &'static [Term],
}

/// One IRI of a vocabulary.
pub(crate) struct Term {
    /// The place of the IRI among the built-in IRIs of all vocabularies. The index of a published term stays, and a new
    /// term gets the lowest one that is free.
    pub(crate) index: u8,
    /// The name of the constant.
    pub(crate) constant: &'static str,
    /// The IRI after the namespace.
    pub(crate) local: &'static str,
    /// What the term stands for, as the rest of a sentence that starts with its name.
    pub(crate) meaning: &'static str,
}

impl Term {
    /// A term at `index`.
    const fn new(index: u8, constant: &'static str, local: &'static str, meaning: &'static str) -> Term {
        Term {
            index,
            constant,
            local,
            meaning,
        }
    }
}

#[cfg(test)]
mod tests;
