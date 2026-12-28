//! The Turtle manifests of the RDF suites.

use crate::manifest::{Case, CaseHash, CaseKind, ManifestError};
use oxrdf::{NamedOrBlankNode, Term, Triple};
use oxttl::TurtleParser;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

/// The base the manifest is read against, so that the files it names are the rest of their IRIs.
const BASE: &str = "http://suite.invalid/";

/// The vocabulary of W3C test manifests.
const MF: &str = "http://www.w3.org/2001/sw/DataAccess/tests/test-manifest#";
/// The RDF vocabulary, for types and lists.
const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
/// The vocabulary of the canonicalization tests.
const RDFC: &str = "https://w3c.github.io/rdf-canon/tests/vocab#";
/// The vocabulary of the syntax tests.
const RDFT: &str = "http://www.w3.org/ns/rdftest#";

/// The properties of a manifest, by subject and predicate.
struct Graph(HashMap<(NamedOrBlankNode, String), Term>);

impl Graph {
    /// The object of one property of a node.
    fn get(&self, subject: &NamedOrBlankNode, namespace: &str, name: &str) -> Option<&Term> {
        self.0.get(&(subject.clone(), format!("{namespace}{name}")))
    }

    /// The object of a property as the node that further properties describe.
    fn node(&self, subject: &NamedOrBlankNode, namespace: &str, name: &'static str) -> Result<NamedOrBlankNode, ManifestError> {
        match self.get(subject, namespace, name) {
            Some(Term::NamedNode(node)) => Ok(node.clone().into()),
            Some(Term::BlankNode(node)) => Ok(node.clone().into()),
            Some(Term::Literal(_)) | None => Err(missing(subject, name)),
        }
    }

    /// The file a property names, relative to the folder of the manifest.
    fn file(&self, subject: &NamedOrBlankNode, directory: &Path, name: &'static str) -> Result<Option<PathBuf>, ManifestError> {
        let Some(Term::NamedNode(node)) = self.get(subject, MF, name) else {
            return Ok(None);
        };
        let relative = node.as_str().strip_prefix(BASE).ok_or_else(|| unknown(subject, node.as_str()))?;
        Ok(Some(directory.join(relative)))
    }
}

/// Reads `manifest.ttl` from the folder of the suite and follows its list of entries.
pub(crate) fn load(directory: &Path) -> Result<Vec<Case>, ManifestError> {
    let path = directory.join("manifest.ttl");
    let text = fs::read(&path).map_err(|source| ManifestError::Read { path: path.clone(), source })?;
    cases(&path, &text, directory)
}

/// The cases of the manifest at `path` that holds `text`, with their files in `directory`.
pub(super) fn cases(path: &Path, text: &[u8], directory: &Path) -> Result<Vec<Case>, ManifestError> {
    let graph = read(path, text)?;
    let manifest = manifest_node(&graph)?;
    let mut list = graph.node(&manifest, MF, "entries")?;
    let mut cases = Vec::new();
    while !matches!(&list, NamedOrBlankNode::NamedNode(node) if node.as_str().strip_prefix(RDF) == Some("nil")) {
        let entry = graph.node(&list, RDF, "first")?;
        cases.push(case(&graph, &entry, directory)?);
        list = graph.node(&list, RDF, "rest")?;
    }
    Ok(cases)
}

/// Parses the manifest into its properties.
fn read(path: &Path, text: &[u8]) -> Result<Graph, ManifestError> {
    let base = format!("{BASE}manifest.ttl");
    let parser = TurtleParser::new().with_base_iri(base.as_str()).map_err(|_| ManifestError::Unknown {
        entry: path.display().to_string(),
        value: base.clone(),
    })?;
    let mut properties = HashMap::new();
    for triple in parser.for_slice(text) {
        let Triple { subject, predicate, object } = triple.map_err(|source| ManifestError::Turtle {
            path: path.to_path_buf(),
            source,
        })?;
        properties.insert((subject, predicate.into_string()), object);
    }
    Ok(Graph(properties))
}

/// The node that lists the entries.
fn manifest_node(graph: &Graph) -> Result<NamedOrBlankNode, ManifestError> {
    let entries = format!("{MF}entries");
    graph
        .0
        .keys()
        .find(|(_, predicate)| *predicate == entries)
        .map(|(subject, _)| subject.clone())
        .ok_or_else(|| ManifestError::Missing {
            entry: "manifest".to_owned(),
            property: "entries",
        })
}

/// Reads the case that one entry describes.
fn case(graph: &Graph, entry: &NamedOrBlankNode, directory: &Path) -> Result<Case, ManifestError> {
    let id = id(entry);
    let kind = kind(graph, entry)?;
    let action = graph.file(entry, directory, "action")?.ok_or_else(|| missing(entry, "action"))?;
    let result = graph.file(entry, directory, "result")?;
    let hash = hash(graph, entry)?;
    Ok(Case {
        id,
        kind,
        action,
        result,
        hash,
    })
}

/// The fragment of an entry, which is the name the suite gives it.
fn id(entry: &NamedOrBlankNode) -> String {
    match entry {
        NamedOrBlankNode::NamedNode(node) => node
            .as_str()
            .rsplit_once('#')
            .map_or_else(|| node.as_str().to_owned(), |(_, fragment)| fragment.to_owned()),
        NamedOrBlankNode::BlankNode(node) => node.as_str().to_owned(),
    }
}

/// The kind the type of an entry names.
fn kind(graph: &Graph, entry: &NamedOrBlankNode) -> Result<CaseKind, ManifestError> {
    let Some(Term::NamedNode(node)) = graph.get(entry, RDF, "type") else {
        return Err(missing(entry, "type"));
    };
    let iri = node.as_str();
    let kind = if let Some(name) = iri.strip_prefix(RDFT) {
        match name {
            "TestNQuadsPositiveSyntax" | "TestNTriplesPositiveSyntax" => Some(CaseKind::PositiveSyntax),
            "TestNQuadsNegativeSyntax" | "TestNTriplesNegativeSyntax" => Some(CaseKind::NegativeSyntax),
            _ => None,
        }
    } else {
        match iri.strip_prefix(RDFC) {
            Some("RDFC10EvalTest") => Some(CaseKind::CanonicalForm),
            Some("RDFC10MapTest") => Some(CaseKind::CanonicalMap),
            Some("RDFC10NegativeEvalTest") => Some(CaseKind::CanonicalRefusal),
            Some(_) | None => None,
        }
    };
    kind.ok_or_else(|| unknown(entry, iri))
}

/// The hash function an entry names, or the default one.
fn hash(graph: &Graph, entry: &NamedOrBlankNode) -> Result<CaseHash, ManifestError> {
    let Some(term) = graph.get(entry, RDFC, "hashAlgorithm") else {
        return Ok(CaseHash::default());
    };
    let Term::Literal(literal) = term else {
        return Err(missing(entry, "hashAlgorithm"));
    };
    match literal.value() {
        "SHA256" => Ok(CaseHash::Sha256),
        "SHA384" => Ok(CaseHash::Sha384),
        other => Err(unknown(entry, other)),
    }
}

/// The error for an entry that lacks a property.
fn missing(entry: &NamedOrBlankNode, property: &'static str) -> ManifestError {
    ManifestError::Missing { entry: id(entry), property }
}

/// The error for an entry with a type or value that no suite defines.
fn unknown(entry: &NamedOrBlankNode, value: &str) -> ManifestError {
    ManifestError::Unknown {
        entry: id(entry),
        value: value.to_owned(),
    }
}
