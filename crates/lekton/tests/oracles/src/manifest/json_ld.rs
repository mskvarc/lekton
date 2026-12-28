//! The JSON manifest of the JSON-LD suite.

use crate::manifest::{Case, CaseHash, CaseKind, ManifestError};
use serde_json::Value;
use std::{fs, path::Path};

/// Reads `toRdf-manifest.jsonld` from the folder of the suite.
pub(crate) fn load(directory: &Path) -> Result<Vec<Case>, ManifestError> {
    let path = directory.join("toRdf-manifest.jsonld");
    let text = fs::read(&path).map_err(|source| ManifestError::Read { path: path.clone(), source })?;
    cases(&path, &text, directory)
}

/// The cases of the manifest at `path` that holds `text`, with their files in `directory`.
pub(super) fn cases(path: &Path, text: &[u8], directory: &Path) -> Result<Vec<Case>, ManifestError> {
    let manifest: Value = serde_json::from_slice(text).map_err(|source| ManifestError::Json {
        path: path.to_path_buf(),
        source,
    })?;
    let entries = manifest.get("sequence").and_then(Value::as_array).ok_or_else(|| ManifestError::Missing {
        entry: "manifest".to_owned(),
        property: "sequence",
    })?;
    entries.iter().map(|entry| case(entry, directory)).collect()
}

/// Reads one entry of the `sequence`, whose files are relative to the folder of the suite.
fn case(entry: &Value, directory: &Path) -> Result<Case, ManifestError> {
    let id = entry
        .get("@id")
        .and_then(Value::as_str)
        .map(|id| id.trim_start_matches('#').to_owned())
        .ok_or_else(|| ManifestError::Missing {
            entry: "manifest".to_owned(),
            property: "@id",
        })?;
    let kind = kind(entry, &id)?;
    let file = |property: &str| entry.get(property).and_then(Value::as_str).map(|name| directory.join(name));
    let action = file("input").ok_or_else(|| ManifestError::Missing {
        entry: id.clone(),
        property: "input",
    })?;
    // A refusal names an error code instead of a file.
    let result = file("expect");
    Ok(Case {
        id,
        kind,
        action,
        result,
        hash: CaseHash::default(),
    })
}

/// The kind the first `@type` of an entry names.
fn kind(entry: &Value, id: &str) -> Result<CaseKind, ManifestError> {
    let types = entry.get("@type").and_then(Value::as_array).ok_or_else(|| ManifestError::Missing {
        entry: id.to_owned(),
        property: "@type",
    })?;
    let names: Vec<&str> = types.iter().filter_map(Value::as_str).collect();
    let kind = match names.first() {
        Some(&"jld:PositiveEvaluationTest") => Some(CaseKind::Evaluation),
        Some(&"jld:NegativeEvaluationTest") => Some(CaseKind::EvaluationRefusal),
        Some(&"jld:PositiveSyntaxTest") => Some(CaseKind::PositiveSyntax),
        Some(_) | None => None,
    };
    kind.ok_or_else(|| ManifestError::Unknown {
        entry: id.to_owned(),
        value: names.join(", "),
    })
}
