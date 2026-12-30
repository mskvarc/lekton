<h1 align="center">lekton</h1>

<p align="center">
  <strong>RDF 1.1 for Rust.</strong><br>
  Parse and write N-Quads and N-Triples, query datasets by pattern, compare them by isomorphism, and canonicalize and hash them with RDFC-1.0 to sign or deduplicate them. Syntax errors give the line and column, no input makes it panic, and it is <code>no_std</code>, with a SIMD parser on AArch64 and x86-64.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#crates">Crates</a> ·
  <a href="#features">Features</a> ·
  <a href="#correctness">Correctness</a> ·
  <a href="#scope">Scope</a> ·
  <a href="#stability">Stability</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/lekton"><img alt="crates.io" src="https://img.shields.io/crates/v/lekton"></a>
  <a href="https://docs.rs/lekton"><img alt="docs.rs" src="https://img.shields.io/docsrs/lekton"></a>
  <a href="#licence"><img alt="licence: MIT OR Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="msrv: 1.89" src="https://img.shields.io/badge/msrv-1.89-orange">
</p>

<p align="center">
  <a href="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml"><img alt="tests" src="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/clippy.yaml"><img alt="clippy" src="https://github.com/mskvarc/lekton/actions/workflows/clippy.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/miri.yaml"><img alt="miri" src="https://github.com/mskvarc/lekton/actions/workflows/miri.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/deny.yaml"><img alt="deny" src="https://github.com/mskvarc/lekton/actions/workflows/deny.yaml/badge.svg"></a>
</p>

---

## Overview

The Resource Description Framework describes data as statements of a subject, a predicate and an object, which a dataset groups into named graphs. `lekton` holds such data in memory. It follows the W3C Recommendations [RDF 1.1 Concepts](https://www.w3.org/TR/rdf11-concepts/), [N-Triples](https://www.w3.org/TR/n-triples/), [N-Quads](https://www.w3.org/TR/n-quads/) and [RDF Dataset Canonicalization](https://www.w3.org/TR/rdf-canon/) (RDFC-1.0).

- A `Document` holds the quads of a dataset together with their terms. Each term has a `TermId`, a small handle that is cheap to copy and compare. Equal terms of a document have equal ids, so comparing terms never looks at text.
- Every quad in a document is valid RDF 1.1. IRIs, language tags and the position of a term in a statement are checked once, before the quad exists.
- A `Pattern` selects quads by any combination of subject, predicate, object and graph.
- A blank node label means something only within its file, so `_:b0` in two files names two nodes. `Document::merge` joins the files and keeps the nodes apart.
- A syntax error has a kind, a line and a column, and the range of bytes it covers.
- `iso` decides whether two datasets are the same apart from the labels of their blank nodes, and gives the mapping between the nodes.
- `canon` gives such datasets one text and one hash, which can be compared, stored or signed.

## Usage

```sh
cargo add lekton
```

Read a text and find statements in it. A pattern matches every quad until it is narrowed.

```rust
use lekton::{nquads, rdf::Pattern};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = nquads::parse(
        r#"
<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> "Alice" .
<http://example.com/alice> <http://xmlns.com/foaf/0.1/knows> <http://example.com/bob> .
"#,
    )?;

    if let Some(alice) = document.get_iri("http://example.com/alice") {
        for quad in document.scan(Pattern::ANY.subject(alice)) {
            println!("{}", quad.display(&document));
        }
    }
    Ok(())
}
```

A text with a mistake is refused with the place of the first one.

```rust
use lekton::nquads;

fn main() {
    let error = nquads::parse("_:alice <http://xmlns.com/foaf/0.1/name> Alice .").unwrap_err();
    assert_eq!((error.line(), error.column()), (1, 42));
    assert_eq!(error.to_string(), "at line 1, column 42, found 'A' where the object belongs, which is an IRI, a blank node or a literal");
}
```

To build a document, add its terms and then the statements that use them. The constants of `vocab` name the terms of RDF, RDF Schema and the XML Schema datatypes. A document prints as N-Quads, and one without named graphs is N-Triples too.

```rust
use lekton::rdf::{Document, LanguageTag, vocab};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = Document::new();
    let book = document.iri("http://example.com/book")?;
    let title = document.lang_literal("Der Prozess", LanguageTag::new("de")?)?;
    document.add(book, vocab::rdfs::LABEL, title)?;
    assert_eq!(
        document.to_string(),
        "<http://example.com/book> <http://www.w3.org/2000/01/rdf-schema#label> \"Der Prozess\"@de .\n"
    );
    Ok(())
}
```

A test or a small document can have its statements in the source, written as N-Triples and N-Quads write them. An IRI with a mistake does not compile.

```rust
use lekton::rdf::{Document, quad, triple};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = Document::new();
    let name = triple!(&mut document; _:alice <"http://xmlns.com/foaf/0.1/name"> "Alice")?;
    let knows = quad!(&mut document; _:alice <"http://xmlns.com/foaf/0.1/knows"> _:bob <"http://example.com/friends">)?;
    document.insert(name)?;
    document.insert(knows)?;
    print!("{document}");
    Ok(())
}
```

Two documents that say the same can label their blank nodes differently. `isomorphic` compares two of them, and the canonical text and its hash serve to find duplicates among many or to sign one.

```rust
use lekton::{canon, nquads, rdf::iso};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let first = nquads::parse("_:a <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
    let second = nquads::parse("_:b <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
    assert!(iso::isomorphic(&first, &second)?);

    let canonical = canon::canonicalize(&first)?;
    assert_eq!(canonical.as_str(), "_:c14n0 <http://xmlns.com/foaf/0.1/name> \"Alice\" .\n");
    assert_eq!(canonical.hash(), canon::canonicalize(&second)?.hash());
    Ok(())
}
```

The folder [crates/lekton/examples](https://github.com/mskvarc/lekton/tree/main/crates/lekton/examples) has thirteen short programs, and the comment at the top of each shows what it prints. `syntax_error` shows where a mistake is, `read_two_files` joins two files, and `canonical_hash` hashes a document. Run one of them with `cargo run --example syntax_error`.

## Crates

| Crate | What it holds |
| --- | --- |
| `lekton` | the public crates below behind one dependency, for applications |
| `lekton-rdf` | terms, datasets, isomorphism and the N-Quads writer, for libraries that take or return RDF |
| `lekton-nquads` | the reader of N-Quads 1.1 and N-Triples 1.1 |
| `lekton-canon` | RDFC-1.0 |

`lekton-scan` holds the scanning kernels that these crates share. It is a part of `lekton` and has no API promise of its own.

## Features

Every feature of `lekton` is on by default. Without `std` the crates need only `alloc`.

| Feature | Default | Enables |
| --- | --- | --- |
| `std` | yes | A random seed for the hash of each dictionary, run-time detection of AVX2 on x86-64, and several threads for texts of 16 MiB and more |
| `nquads` | yes | `lekton::nquads`, which reads N-Quads and N-Triples |
| `canon` | yes | `lekton::canon`, which canonicalizes and hashes with RDFC-1.0 |

Every crate needs Rust 1.89 or later. Raising that is a minor release, never a patch release. To build without SIMD, set `RUSTFLAGS="--cfg lekton_scalar"`.

## Correctness

- No input makes the library panic, and no nesting in the input overflows the stack.
- Comparing and canonicalizing can take exponential time on data made for that purpose, so both count their steps, stop after a budget and return an error.
- Every crate forbids `unsafe` except `lekton-scan`, which searches bytes with NEON, SSE2 and AVX2. Each of its back ends is tested and fuzzed against a scalar reference, and Miri runs its tests on AArch64 and x86-64.
- The W3C test suites for N-Triples, N-Quads and RDFC-1.0 pass, invalid files included.
- What the parser accepts is tested on random lines, valid and broken ones, and a document that is written and read again is isomorphic to the first.
- Isomorphism is tested against a search through all mappings, and canonicalization against the steps of RDFC-1.0 written out as the specification has them.
- The tests run on AArch64, x86-64, i686 and big-endian s390x, and on Linux, macOS and Windows.

## Scope

The library reads RDF 1.1. RDF 1.2 syntax is reported as not supported, and generalized RDF is not read. Where the standards leave something open, the library takes these readings.

- A blank node label holds no `:`, as the errata of RDF 1.1 and the W3C tests ask.
- Spaces and tabs can stand between any two terminals of a line, also where nothing has to be kept apart, so `"a" @en` and `"1" ^^ <http://example.com/number>` are literals.
- An IRI has to be valid after RFC 3987 and a language tag well-formed after RFC 5646, which the grammars of the two formats alone do not demand. Tags are kept, compared and written in lowercase.
- A literal that names `rdf:langString` or `rdf:dirLangString` as its datatype is refused, and so is a text that begins with a byte order mark.
- RDFC-1.0 allows more than one canonical text for a few datasets with named graphs. `lekton` always gives the same one, and another implementation can give another.

## Stability

The crates are released together under one version and follow [Semantic Versioning](https://semver.org). `lekton-scan` shares the version and has no API promise of its own. The canonical text and the hash of a dataset stay the same between releases, unless one of them corrects a departure from RDFC-1.0 or follows a corrected RDFC-1.0, which the changelog then names. The values of ids, the text of error messages and `Debug` output can change in any release. So can the default budgets, the number of steps that a dataset needs, the length from which on a text is read with several threads, the number of these threads, and the time and memory that an operation takes.

## Documentation

The API reference is on [docs.rs](https://docs.rs/lekton). The [contributing guide](https://github.com/mskvarc/lekton/blob/main/CONTRIBUTING.md) covers the setup and the checks a pull request must pass.

## Community

Report bugs and suggest features in [issues](https://github.com/mskvarc/lekton/issues), and ask questions in [discussions](https://github.com/mskvarc/lekton/discussions). Report a vulnerability privately, as the [security policy](https://github.com/mskvarc/lekton/blob/main/SECURITY.md) describes. Everyone who takes part follows the [Code of Conduct](https://github.com/mskvarc/lekton/blob/main/CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
