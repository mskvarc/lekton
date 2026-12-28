//! The W3C suite for the conversion of JSON-LD to RDF.

use crate::conversion::{expand, to_document};
use anyhow::{Context, bail, ensure};
use jsonld::{FsLoader, IriBuf, Options, ProcessingMode, RemoteDocumentReference, rdfx::generator};
use lekton::{
    nquads,
    rdf::{Position, PositionError, iso},
};
use lekton_oracles::{
    manifest::{Case, CaseKind, load},
    suite::{Suite, root},
};
use serde_json::Value;
use std::{collections::BTreeMap, fs};

/// The address that the names of files in the manifest are relative to.
const BASE: &str = "https://w3c.github.io/json-ld-api/tests/";

/// A case with what only this suite says about one.
struct Conversion {
    /// The id, the kind and the files.
    case: Case,
    /// The address of the input.
    input: IriBuf,
    /// The options the case asks for.
    options: Options,
    /// The error code that a refusal has.
    code: Option<String>,
}

/// The address of a file that the manifest names.
fn address(name: &str) -> anyhow::Result<IriBuf> {
    Ok(IriBuf::new(format!("{BASE}{name}"))?)
}

/// The options of an entry of the manifest.
fn options(entry: &Value) -> anyhow::Result<Options> {
    let mut options = Options::default();
    let Some(given) = entry.get("option") else {
        return Ok(options);
    };
    let text = |name: &str| given.get(name).and_then(Value::as_str);
    if text("processingMode").or_else(|| text("specVersion")) == Some("json-ld-1.0") {
        options.processing_mode = ProcessingMode::JsonLd1_0;
    }
    options.base = text("base").map(IriBuf::new).transpose()?;
    options.expand_context = text("expandContext").map(address).transpose()?.map(RemoteDocumentReference::Iri);
    options.rdf_direction = text("rdfDirection").map(str::parse).transpose()?;
    options.produce_generalized_rdf = given.get("produceGeneralizedRdf") == Some(&Value::Bool(true));
    Ok(options)
}

/// Every case of the suite in the order of the manifest.
fn conversions() -> anyhow::Result<Vec<Conversion>> {
    let text = fs::read(Suite::JsonLdToRdf.directory().join("toRdf-manifest.jsonld"))?;
    let manifest: Value = serde_json::from_slice(&text)?;
    let entries = manifest.get("sequence").and_then(Value::as_array).context("the manifest has no sequence")?;
    let cases = load(Suite::JsonLdToRdf)?;
    ensure!(cases.len() == entries.len(), "{} cases of {} entries", cases.len(), entries.len());
    let with_settings = |(case, entry): (Case, &Value)| {
        let property = |name: &str| entry.get(name).and_then(Value::as_str);
        Ok(Conversion {
            input: address(property("input").context("a case has no input")?)?,
            options: options(entry)?,
            code: property("expectErrorCode").map(str::to_owned),
            case,
        })
    };
    cases.into_iter().zip(entries).map(with_settings).collect()
}

/// Reads the files of the suite in place of the addresses they are published at.
fn loader() -> anyhow::Result<FsLoader> {
    let mut loader = FsLoader::new();
    loader.mount(IriBuf::new(BASE)?, Suite::JsonLdToRdf.directory());
    Ok(loader)
}

/// The reason for each case that is left out, by its id.
fn skips() -> anyhow::Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(root().join("json-ld-toRdf-skips.tsv"))?;
    text.lines()
        .map(|line| {
            let (id, reason) = line.split_once('\t').with_context(|| format!("no reason in {line:?}"))?;
            Ok((id.to_owned(), reason.to_owned()))
        })
        .collect()
}

/// Runs one case.
fn run(conversion: Conversion, loader: &FsLoader) -> anyhow::Result<()> {
    let Conversion { case, input, options, code } = conversion;
    let expanded = expand(&RemoteDocumentReference::Iri(input), generator::Blank::new(), loader, options);
    match case.kind {
        CaseKind::Evaluation => {
            let document = to_document(&mut expanded?)?;
            let expected = nquads::parse(&fs::read_to_string(case.result.context("the case has no result")?)?)?;
            ensure!(iso::isomorphic(&document, &expected)?, "converted to\n{document}and expected is\n{expected}");
        }
        CaseKind::PositiveSyntax => {
            let document = to_document(&mut expanded?)?;
            let again = nquads::parse(&document.to_string())?;
            ensure!(iso::isomorphic(&document, &again)?, "converted to\n{document}and read again as\n{again}");
        }
        CaseKind::EvaluationRefusal => {
            let code = code.context("the case names no error code")?;
            let found = expanded.err().context("the document was converted")?.code();
            ensure!(found.as_str() == code, "the error code is {found} and not {code}");
        }
        CaseKind::NegativeSyntax | CaseKind::CanonicalForm | CaseKind::CanonicalMap | CaseKind::CanonicalRefusal => {
            bail!("no conversion to RDF")
        }
    }
    Ok(())
}

#[test]
fn json_ld_to_rdf_suite_runs_every_case() {
    let (loader, skips) = (loader().unwrap(), skips().unwrap());
    let conversions = conversions().unwrap();
    let count = conversions.len();
    let (mut passed, mut skipped, mut failures) = (0, 0, Vec::new());
    for conversion in conversions {
        let id = conversion.case.id.clone();
        if skips.contains_key(&id) {
            eprintln!("suite json-ld-toRdf: skipped {id}");
            skipped += 1;
            continue;
        }
        match run(conversion, &loader) {
            Ok(()) => passed += 1,
            Err(error) => failures.push(format!("{id}: {error:#}")),
        }
    }
    eprintln!("suite json-ld-toRdf: passed={passed} skipped={skipped}");
    assert!(failures.is_empty(), "{} cases failed\n{}", failures.len(), failures.join("\n"));
    assert_eq!((count, skipped), (467, skips.len()));
    assert_eq!(passed + skipped, count);
}

#[test]
fn a_blank_node_for_a_predicate_is_refused() {
    let loader = loader().unwrap();
    let generalized: Vec<Conversion> = conversions()
        .unwrap()
        .into_iter()
        .filter(|conversion| conversion.options.produce_generalized_rdf)
        .collect();
    assert_eq!(generalized.len(), 2);
    for Conversion { case, input, options, .. } in generalized {
        let mut expanded = expand(&RemoteDocumentReference::Iri(input), generator::Blank::new(), &loader, options).unwrap();
        let refused = to_document(&mut expanded).unwrap_err();
        let position = refused.downcast_ref::<PositionError>().map(PositionError::position);
        assert_eq!(position, Some(Position::Predicate), "{}", case.id);
    }
}
