<h1 align="center">lekton-rdf</h1>

<p align="center">
  <strong>The RDF 1.1 core of lekton.</strong><br>
  Build, query, merge, compare and write RDF datasets. Statements are valid by construction, terms are interned behind small copyable ids, and IRIs in the source are checked at compile time. It is <code>no_std</code> and never panics.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/lekton-rdf"><img alt="crates.io" src="https://img.shields.io/crates/v/lekton-rdf"></a>
  <a href="https://docs.rs/lekton-rdf"><img alt="docs.rs" src="https://img.shields.io/docsrs/lekton-rdf"></a>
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

RDF 1.1 terms, datasets, isomorphism and the N-Quads writer, following RDF 1.1 Concepts. It is `no_std` and panic-free. A library that takes or returns RDF depends on this crate.

## Usage

```sh
cargo add lekton-rdf
```

```rust
use lekton_rdf::{Document, vocab};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut document = Document::new();
    let alice = document.iri("http://example.com/alice")?;
    let name = document.string("Alice")?;
    document.add(alice, vocab::rdfs::LABEL, name)?;
    print!("{document}");
    Ok(())
}
```

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
