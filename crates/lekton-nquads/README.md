<h1 align="center">lekton-nquads</h1>

<p align="center">
  <strong>RDF 1.1 N-Quads and N-Triples for Rust.</strong><br>
  Parse a whole text or one statement at a time, and write it back in canonical spelling. Errors give the line, the column and the byte range, large texts are read with several threads, and the <code>no_std</code> SIMD parser never panics.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/lekton-nquads"><img alt="crates.io" src="https://img.shields.io/crates/v/lekton-nquads"></a>
  <a href="https://docs.rs/lekton-nquads"><img alt="docs.rs" src="https://img.shields.io/docsrs/lekton-nquads"></a>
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

Reads and writes the syntaxes of the W3C Recommendations RDF 1.1 N-Quads and RDF 1.1 N-Triples. Every N-Triples text is an N-Quads text too, and an option refuses graph names. Each line is written as canonical N-Quads spells it.

## Usage

```sh
cargo add lekton-nquads
```

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = lekton_nquads::parse("<http://example.com/alice> <http://xmlns.com/foaf/0.1/name> \"Alice\" .")?;
    println!("{} statements", document.len());
    print!("{document}");
    Ok(())
}
```

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
