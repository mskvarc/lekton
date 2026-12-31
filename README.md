# `lekton`

`lekton` loads RDF into memory, searches it and writes it again. RDF describes things in statements, such as `<http://example.org/lamp> <https://schema.org/name> "Desk lamp"`. `lekton` can also tell you whether two files say the same, and write a canonical form that you can hash or sign.

On a laptop CPU from 2017, one core loads 100,000 statements in less than a tenth of a second, as the [benchmarks](#benchmarks) show. The formats are N-Quads and N-Triples. No input makes a function panic. `lekton` works without the standard library but needs an allocator, and it uses SIMD on AArch64 and x86-64.

<!-- badges: alloc crate/lekton ci/corpus rdf/1.1=https://www.w3.org/TR/rdf11-concepts/ n-quads/1.1=https://www.w3.org/TR/n-quads/ n-triples/1.1=https://www.w3.org/TR/n-triples/ rdfc/1.0=https://www.w3.org/TR/rdf-canon/ -->

<p>
  <a href="https://crates.io/crates/lekton"><img alt="latest version on crates.io" src="https://img.shields.io/crates/v/lekton?style=plastic&amp;labelColor=14284c&amp;label=crates.io&amp;color=005fb9"></a>
  <a href="https://docs.rs/lekton"><img alt="documentation on docs.rs" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=docs&amp;message=docs.rs&amp;color=005fb9"></a>
  <a href="#licence"><img alt="licence" src="https://img.shields.io/crates/l/lekton?style=plastic&amp;labelColor=14284c&amp;label=licence&amp;color=1f7a37"></a>
  <a href="#stability"><img alt="oldest supported rust version" src="https://img.shields.io/crates/msrv/lekton?style=plastic&amp;labelColor=14284c&amp;label=rust&amp;color=b45309"></a>
  <a href="#features"><img alt="supports no_std + alloc" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=supports&amp;message=no_std+%2B+alloc&amp;color=b45309"></a>
  <br>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/tests.yaml?query=branch%3Amain"><img alt="tests" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/tests.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=tests"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/miri.yaml?query=branch%3Amain"><img alt="miri" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/miri.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=miri"></a>
  <a href="https://github.com/mskvarc/lekton/actions/workflows/corpus.yaml?query=branch%3Amain"><img alt="corpus" src="https://img.shields.io/github/actions/workflow/status/mskvarc/lekton/corpus.yaml?style=plastic&amp;labelColor=14284c&amp;branch=main&amp;event=push&amp;label=corpus"></a>
  <a href="https://www.w3.org/TR/rdf11-concepts/"><img alt="implements rdf 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rdf&amp;message=1.1&amp;color=6f42c1"></a>
  <a href="https://www.w3.org/TR/n-quads/"><img alt="implements n-quads 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=n-quads&amp;message=1.1&amp;color=6f42c1"></a>
  <a href="https://www.w3.org/TR/n-triples/"><img alt="implements n-triples 1.1" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=n-triples&amp;message=1.1&amp;color=6f42c1"></a>
  <a href="https://www.w3.org/TR/rdf-canon/"><img alt="implements rdfc 1.0" src="https://img.shields.io/static/v1?style=plastic&amp;labelColor=14284c&amp;label=rdfc&amp;message=1.0&amp;color=6f42c1"></a>
</p>

**Use** &nbsp;[Getting&nbsp;started](#getting-started) · [Find](#find-statements) · [Graphs](#use-named-graphs) · [Build](#build-a-document) · [Errors](#show-what-is-wrong) · [Join](#join-files) · [Compare](#compare-two-documents) · [Hash](#hash-a-document) · [Many&nbsp;datasets](#share-terms-between-datasets) · [Large&nbsp;or&nbsp;hostile&nbsp;data](#handle-large-or-hostile-data) · [Examples](#complete-examples)<br>
**Details** &nbsp;[Why&nbsp;`lekton`](#why-lekton) · [Crates](#crates) · [Where&nbsp;it&nbsp;fits](#where-it-fits) · [Comparison](#comparison) · [Standards](#standards) · [Features](#features) · [Stability](#stability) · [Correctness](#correctness) · [Benchmarks](#benchmarks)<br>
**Project** &nbsp;[Community](#community) · [Licence](#licence)

## What is RDF

Each statement in RDF has a subject, a predicate and an object. A set of statements is a graph. A dataset has one default graph, and it can have more graphs with names. In N-Quads, a statement can end with the name of its graph. Without a name, it is in the default graph.

The parts of a statement are called terms. There are three kinds.

| Term | What it is |
|---|---|
| IRI | The name of a thing or a property, such as `<http://example.org/lamp>` |
| Literal | A value, such as `"Desk lamp"`, or `"lampe"@fr` with a language |
| Blank node | A thing without a name, such as `_:b0`. The label only counts within its file |

## Getting started

```bash
cargo add lekton
```

`nquads::parse` returns a `Document`, which holds the statements and their terms. A `Pattern` picks some of the statements. This prints everything that a file says about a lamp.

```rust
use lekton::{nquads, rdf::Pattern};

const PRODUCTS: &str = r#"
<http://example.org/lamp> <https://schema.org/name> "Desk lamp" .
<http://example.org/lamp> <https://schema.org/offers> _:offer .
_:offer <https://schema.org/price> "19.90" .
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let products = nquads::parse(PRODUCTS)?;
    assert_eq!(products.len(), 3);

    let lamp = products.get_iri("http://example.org/lamp").ok_or("no lamp")?;
    for statement in products.scan(Pattern::ANY.subject(lamp)) {
        println!("{}", statement.display(&products));
    }
    Ok(())
}
```

For a file, read the text with `std::fs::read_to_string` first. The full API is on [docs.rs](https://docs.rs/lekton). There are also [complete examples](#complete-examples) that you can run.

## Why `lekton`

I wrote `lekton` as the base for version 1 of [`jsonld`](https://crates.io/crates/jsonld), my library for JSON-LD. Its 0.x versions use [`rdfx`](https://crates.io/crates/rdfx), an older crate of mine. `lekton` isn't built on that one. It has a new design and shares no code with `rdfx`.

## Crates

| Crate | Who needs it |
|---|---|
| **`lekton`** | Applications. It has the other three as `rdf`, `nquads` and `canon` |
| [`lekton-rdf`](https://crates.io/crates/lekton-rdf) | Libraries that take or return RDF and don't read text |
| [`lekton-nquads`](https://crates.io/crates/lekton-nquads) | Libraries that read N-Quads or N-Triples |
| [`lekton-canon`](https://crates.io/crates/lekton-canon) | Libraries that hash or sign RDF |

`lekton-scan` is an internal part of these crates. Any release can change it, so don't depend on it.

## Usage

The examples are about products and their prices, described with the terms of [schema.org](https://schema.org). An offer is a blank node in them, because it has no name of its own.

### Find statements

A document gives each of its terms a `TermId`, which is cheap to copy and compare. `get_iri` and `get_string` return the id of a term, or `None` if the document doesn't have it. `resolve` returns the term for an id.

The result of one search goes into the next. This finds the price of a product by its name.

```rust
use lekton::nquads;
use lekton::rdf::{Document, Pattern};

const PRODUCTS: &str = r#"
<http://example.org/lamp> <https://schema.org/name> "Desk lamp" .
<http://example.org/lamp> <https://schema.org/offers> _:offer .
_:offer <https://schema.org/price> "19.90" .
"#;

fn price_of<'a>(name: &str, products: &'a Document) -> Option<&'a str> {
    let has_name = products.get_iri("https://schema.org/name")?;
    let has_offer = products.get_iri("https://schema.org/offers")?;
    let has_price = products.get_iri("https://schema.org/price")?;

    let name = products.get_string(name)?;
    let named = Pattern::ANY.predicate(has_name).object(name);
    let product = products.subjects(named).next()?;

    let offers = Pattern::ANY.subject(product).predicate(has_offer);
    let offer = products.objects(offers).next()?;
    let prices = Pattern::ANY.subject(offer).predicate(has_price);
    let price = products.objects(prices).next()?;
    Some(products.resolve(price)?.as_literal()?.lexical())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let products = nquads::parse(PRODUCTS)?;
    assert_eq!(price_of("Desk lamp", &products), Some("19.90"));
    assert_eq!(price_of("Floor lamp", &products), None);
    Ok(())
}
```

`subjects`, `predicates` and `objects` return each term once, and `scan` returns whole statements.

Don't use an id with another document. It usually names nothing there, but it can also name a different term. The constants in `vocab` work with every document.

### Use named graphs

A named graph can say where a statement comes from. Here, each shop has its own graph, and the graph tells you which shop sells a product.

```rust
use lekton::nquads;
use lekton::rdf::{GraphName, Pattern};

const SHOPS: &str = r#"
_:b0 <https://schema.org/name> "Desk lamp" <http://shop-a.example/> .
_:b1 <https://schema.org/name> "Office chair" <http://shop-a.example/> .
_:b2 <https://schema.org/name> "Desk lamp" <http://shop-b.example/> .
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let products = nquads::parse(SHOPS)?;
    let lamp = products.get_string("Desk lamp").ok_or("no lamp")?;
    for statement in products.scan(Pattern::ANY.object(lamp)) {
        if let GraphName::Named(shop) = statement.graph() {
            println!("{} sells it", shop.display(&products));
        }
    }

    let shop = products.get_iri("http://shop-a.example/").ok_or("no shop")?;
    assert_eq!(products.graph(shop).len(), 2);
    Ok(())
}
```

A pattern looks in all graphs until you pick one with `graph` or `default_graph`. `add_to_graph` adds a statement to a named graph.

### Build a document

Add the terms first, and then the statements that use them. This turns your own type into RDF.

```rust
use lekton::rdf::{Document, TermError, vocab};

struct Product {
    id: &'static str,
    name: &'static str,
    price: &'static str,
}

fn to_rdf(products: &[Product]) -> Result<Document, TermError> {
    let mut document = Document::new();
    let product_type = document.iri("https://schema.org/Product")?;
    let has_name = document.iri("https://schema.org/name")?;
    let has_offer = document.iri("https://schema.org/offers")?;
    let has_price = document.iri("https://schema.org/price")?;

    for product in products {
        let id = document.iri(&format!("http://example.org/{}", product.id))?;
        let name = document.string(product.name)?;
        let offer = document.fresh_blank()?;
        let price = document.string(product.price)?;
        document.add(id, vocab::rdf::TYPE, product_type)?;
        document.add(id, has_name, name)?;
        document.add(id, has_offer, offer)?;
        document.add(offer, has_price, price)?;
    }
    Ok(document)
}

fn main() -> Result<(), TermError> {
    let lamp = Product { id: "lamp", name: "Desk lamp", price: "19.90" };
    let text = to_rdf(&[lamp])?.to_string();
    assert_eq!(text.lines().count(), 4);
    assert!(text.contains(r#"<https://schema.org/name> "Desk lamp" ."#));

    // An id with a space doesn't make a valid IRI.
    let chair = Product { id: "office chair", name: "Chair", price: "89.00" };
    assert!(to_rdf(&[chair]).is_err());
    Ok(())
}
```

`vocab` has the terms of RDF, RDF Schema and the datatypes of XML Schema. In RDF, a literal can't be a subject and a blank node can't be a predicate, so `add` returns an error for them.

A document prints as N-Quads, and one without named graphs is N-Triples too. The order of the lines isn't specified. Use a `BufWriter` when you write to a file, because the text comes in many small pieces.

### Show what is wrong

`parse` stops at the first mistake. The error has the line and the column for people, and the range of bytes for an editor.

```rust
use lekton::nquads;

const FILE: &str = r#"
<http://example.org/lamp> <https://schema.org/name> "Desk lamp" .
<http://example.org/chair> <https://schema.org/name> "Office chair .
"#;

fn main() {
    let error = nquads::parse(FILE).unwrap_err();
    let (line, column) = (error.line(), error.column());
    assert_eq!(
        format!("products.nq:{line}:{column}: {}", error.message()),
        "products.nq:3:54: the literal has no closing `\"` on its line"
    );
    assert_eq!(&FILE[error.span()], "\"Office chair .");
}
```

### Join files

Many programs call their blank nodes `_:b0`, `_:b1` and so on. If two files have a `_:b0`, these are two different nodes. `merge` keeps them apart. If you put the texts of both files together instead, they become one.

```rust
use lekton::{nquads, rdf::Pattern};

const SHOP_A: &str = "_:b0 <https://schema.org/price> \"19.90\" .\n";
const SHOP_B: &str = "_:b0 <https://schema.org/price> \"17.50\" .\n";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut offers = nquads::parse(SHOP_A)?;
    offers.merge(&nquads::parse(SHOP_B)?)?;
    assert_eq!(offers.subjects(Pattern::ANY).count(), 2);

    // This gives you a single offer with two prices.
    let wrong = nquads::parse(&format!("{SHOP_A}{SHOP_B}"))?;
    assert_eq!(wrong.subjects(Pattern::ANY).count(), 1);
    Ok(())
}
```

### Compare two documents

Two documents can say the same with other labels and in another order. `iso::isomorphic` ignores both, so it suits tests of a program that writes RDF.

```rust
use lekton::nquads;
use lekton::rdf::{Document, TermError, iso, triple};

/// The function to test.
fn export() -> Result<Document, TermError> {
    let mut document = Document::new();
    let price = triple!(
        &mut document;
        _:b7 <"https://schema.org/price"> "19.90"
    )?;
    let offer = triple!(
        &mut document;
        <"http://example.org/lamp"> <"https://schema.org/offers"> _:b7
    )?;
    document.insert_all([price, offer])?;
    Ok(document)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let expected = nquads::parse(
        r#"
<http://example.org/lamp> <https://schema.org/offers> _:offer .
_:offer <https://schema.org/price> "19.90" .
"#,
    )?;
    assert!(iso::isomorphic(&export()?, &expected)?);
    Ok(())
}
```

`triple!` and `quad!` look like N-Triples and N-Quads, but their IRIs are in quotes. They check the IRIs when you compile. If you need to know which blank node is which, `iso::bijection` returns the pairs.

### Hash a document

`canonicalize` gives the blank nodes new labels that depend only on the data, and sorts the lines. Documents that say the same then have the same text and the same hash. You can store the hash, or sign it with another crate. This uses it to drop records that arrive twice.

```rust
use std::collections::HashSet;

use lekton::{canon, nquads};

const RECORDS: [&str; 3] = [
    r#"
<http://example.org/lamp> <https://schema.org/offers> _:offer .
_:offer <https://schema.org/price> "19.90" .
"#,
    // The same again, from a program that uses other labels.
    r#"
_:b0 <https://schema.org/price> "19.90" .
<http://example.org/lamp> <https://schema.org/offers> _:b0 .
"#,
    r#"
<http://example.org/chair> <https://schema.org/offers> _:b0 .
_:b0 <https://schema.org/price> "89.00" .
"#,
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut seen = HashSet::new();
    let mut new = Vec::new();
    for record in RECORDS {
        let canonical = canon::canonicalize(&nquads::parse(record)?)?;
        if seen.insert(canonical.hash()) {
            new.push(canonical.into_string());
        }
    }
    assert_eq!(new.len(), 2);
    assert_eq!(
        new[0],
        r#"<http://example.org/lamp> <https://schema.org/offers> _:c14n0 .
_:c14n0 <https://schema.org/price> "19.90" .
"#
    );
    Ok(())
}
```

A hash prints as hexadecimal digits, and `matches_hex` compares it with digits that you stored. The hash function is SHA-256. With `canon::Options`, you can also use SHA-384 or SHA-512. The new labels depend on it too, so only compare results of the same function.

### Share terms between datasets

A `Document` is a `Dataset` together with the `Dictionary` of its terms. If you hold many small datasets, such as one for each record, they can share one `Dictionary`. Each term is then stored once, and you can search all of them with the same id.

```rust
use lekton::nquads;
use lekton::rdf::{Dictionary, Pattern};

const RECORDS: [&str; 3] = [
    "_:b0 <https://schema.org/itemOffered> <http://example.org/lamp> .",
    "_:b0 <https://schema.org/itemOffered> <http://example.org/chair> .",
    "_:b0 <https://schema.org/itemOffered> <http://example.org/lamp> .",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut terms = Dictionary::new();
    let mut records = Vec::new();
    for record in RECORDS {
        records.push(nquads::parse_into(record, &mut terms)?);
    }

    let lamp = terms.get_iri("http://example.org/lamp").ok_or("no lamp")?;
    let about_lamp = Pattern::ANY.object(lamp);
    records.retain(|record| record.scan(about_lamp).next().is_some());
    assert_eq!(records.len(), 2);

    // A dataset only has ids, so a view adds the terms to print it.
    print!("{}", records[0].view(&terms));
    Ok(())
}
```

### Handle large or hostile data

Somebody can make a small file that would take years to canonicalise, and comparing has the same problem. `lekton` therefore counts its steps, and returns an error of the kind `BudgetExceeded` when a budget runs out. Keep the default budget for data from outside.

Long lists in your own data can need a higher budget. If you turn GeoJSON into RDF with JSON-LD, for example, each point of a line becomes a list. A line with more than about 1,200 points then needs more than the default. `canon::Options` and `iso::Options` set the budget.

`parse` needs the whole text in memory. From 16&nbsp;MiB on, it uses several threads, and `nquads::Options` can limit their number. A larger file can be read line by line with `statements_in`, which remembers the labels of the blank nodes. The [program that filters a large file](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/filter_large_file.rs) needs the same memory for a file of any size.

### Complete examples

Each of these programs answers one question and points out a mistake that is easy to make. In a clone of the repository, the command `cargo run --example load_files` runs the first one.

- [Load several files into one document](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/load_files.rs)
- [Take the statements that you need out of a very large file](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/filter_large_file.rs)
- [Find the cheapest offer](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/cheapest_offer.rs)
- [Show a name in the language of the reader](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/name_in_a_language.rs)
- [Replace the data of one source and keep the rest](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/update_a_source.rs)
- [Find out whether data has changed since the last time](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/has_it_changed.rs)
- [Test code that writes RDF](https://github.com/mskvarc/lekton/blob/main/crates/lekton/examples/test_an_export.rs)

## Where it fits

`lekton` is a good fit in these cases.

- You load or compare a lot of RDF. At the times under [Benchmarks](#benchmarks), one core loads 100 million statements from web pages in about a minute and a half. With [`sophia`](https://crates.io/crates/sophia), that takes eight and a half minutes, and with [`oxrdf`](https://crates.io/crates/oxrdf) almost 13.
- You hash, sign or compare RDF that other people send you, such as Verifiable Credentials. `lekton` stops when a file is made to take hours. `oxrdf` has no limit, and the limit of `sophia` can also refuse harmless data.
- You keep many small datasets in memory, such as one for each message, and they use the same terms.

Something else is a better fit in these.

- Your files are Turtle, TriG or RDF/XML. Use [`oxttl`](https://crates.io/crates/oxttl) or [`oxrdfxml`](https://crates.io/crates/oxrdfxml). For JSON-LD, there is [`jsonld`](https://crates.io/crates/jsonld), which I also write.
- You want to ask questions in SPARQL, or have more data than fits into memory. [`oxigraph`](https://crates.io/crates/oxigraph) is a database that does both.
- You need RDF 1.2, for example for statements about statements. `sophia` reads it, and so does `oxttl` with its `rdf-12` feature.

## Comparison

This is where the crates behave differently. The versions are `oxrdf` 0.3.6 with `oxttl` 0.2.6, and `sophia` 0.10.0.

| | `lekton` | `oxrdf` and `oxttl` | `sophia` |
|---|---|---|---|
| Formats | N-Quads and N-Triples | also Turtle, TriG and N3 | also Turtle and TriG, and more with features |
| Input | a `&str` | bytes or a `Read` | a `&str` or a `BufRead` |
| `_:b0` in two files | two nodes | one node | two nodes |
| Limit when it compares or canonicalises | a budget, which you can change | none | six nodes that look alike |
| `"a"@en-GB` | becomes `en-gb` | becomes `en-gb` | kept |
| Without the standard library | yes, with an allocator | no | no |

You can change the limit of `sophia` when it canonicalises, but not when it compares.

## Standards

| Standard | What `lekton` covers |
|---|---|
| [RDF&nbsp;1.1 Concepts](https://www.w3.org/TR/rdf11-concepts/) | Terms, statements and datasets, and when two datasets are the same |
| [N-Quads](https://www.w3.org/TR/n-quads/) | Reading and writing |
| [N-Triples](https://www.w3.org/TR/n-triples/) | Reading and writing |
| [RDFC-1.0](https://www.w3.org/TR/rdf-canon/) | The canonical form and its hash |
| [RFC&nbsp;3987](https://www.rfc-editor.org/rfc/rfc3987) | Which IRIs are valid |
| [RFC&nbsp;5646](https://www.rfc-editor.org/rfc/rfc5646) | Which language tags are well-formed |

`lekton` doesn't read RDF 1.2, or generalised RDF, in which a blank node can be a predicate.

The standards leave some choices open, and in some places `lekton` is stricter than the grammar.

- The label of a blank node can't have a `:`. The grammar allows it, but the errata and the tests of the W3C don't.
- White space can stand between any two parts of a line, so `"a" @en` is the same as `"a"@en`.
- An IRI has to be valid and a language tag well-formed, also where the grammar is more lenient. `<http://example.org/%zz>` is an error.
- Language tags become lowercase, so `"a"@en-GB` is written as `"a"@en-gb`. A program that keeps the capitals gets another hash.
- A literal can't name `rdf:langString` or `rdf:dirLangString` as its datatype, and a text can't begin with a byte order mark.
- For a few datasets with named graphs, RDFC-1.0 allows more than one canonical form. `lekton` always gives you the same one, but another program can give you another. The W3C has an [issue](https://github.com/w3c/rdf-canon/issues/233) about them.

## Features

| Feature | What it adds |
|---|---|
| `std` | Random seeds for the hash tables, and several threads for large texts |
| `nquads` | `lekton::nquads`, which reads N-Quads and N-Triples |
| `canon` | `lekton::canon`, which canonicalises and hashes |

All three are on by default. With default features off, you can still build, search, compare and write documents, and `lekton` only needs an allocator.

Without `std`, the seed of the hash tables is the same in every run. That can also happen on `wasm32-unknown-unknown`, where the standard library has no random numbers. Somebody who chooses the terms can slow down lookups there, so limit the size of a text from outside. Without `std`, all documents also start with the same ids, so an id from the wrong document usually names a wrong term.

To build without SIMD, set `RUSTFLAGS="--cfg lekton_scalar"`.

## Stability

`lekton` follows [Semantic Versioning](https://semver.org), and its crates always have the same version. It needs Rust 1.89.0 or later, and I only raise that in a minor release.

You can store a canonical form or its hash, because later releases give you the same one. The exceptions are a bug in `lekton` and a correction of RDFC-1.0 by the W3C, and the changelog says so when that happens. A later release can need more steps for the same dataset. If the budget runs out then, raise it.

A release that fixes a departure from a standard can change what `lekton` accepts, or how it writes a term. The changelog says so when that happens. IRIs are checked by [`iri-rs`](https://crates.io/crates/iri-rs) and language tags by [`endonym`](https://crates.io/crates/endonym), so an update of one of them can also change which ones are valid.

A minor release can add kinds of errors, and an error that you get today can then have one of the new kinds. In a `match`, only the constants in `vocab` are sure to keep working as patterns. Others, such as `Pattern::ANY`, can stop.

Any release can change the order of statements and the values of ids. The wording of an error message, the bytes that it points to and the `Debug` output can change too, and so can the default budgets and how long something takes.

## Correctness

`lekton` passes the W3C tests for N-Quads, N-Triples and RDFC-1.0, which are 243 in total. The tests also check about 3,200 files from the test suites of other RDF libraries and of the W3C, and read 3.5 million statements of real data. The sources are in the [list of test suites](https://github.com/mskvarc/lekton/blob/main/crates/lekton/tests/suites/sources.md) and in the [list of larger files](https://github.com/mskvarc/lekton/blob/main/crates/lekton/tests/corpus/sources.md).

- The parser is compared with `oxttl` and with a slow parser that follows the grammar of the standards rule by rule. They have to agree on every text, except where `lekton` is [stricter on purpose](#standards).
- On small datasets, comparing is tested against trying every way to match the blank nodes, and the canonical form against RDFC-1.0 written out step by step. For 1,243 datasets, the hash has to be the one that at least two of three programs in Go, JavaScript and Ruby give.
- All tests run on Linux, macOS and Windows, and on x86-64 and AArch64. Those of the inner crates also run on i686 and on big-endian s390x.
- `unsafe` is forbidden in every crate except `lekton-scan`, which needs it for the SIMD code. That code is compared with scalar code, and Miri runs its tests on AArch64 and x86-64.
- The parser, comparing and canonicalising are fuzzed. Deeply nested data is also tested on a small stack.

## Benchmarks

I measured the time on real data with one thread, on an Intel Core i5-8250U that is fixed at 1.6&nbsp;GHz. Lower is better.

<!-- table: short Load_100,000_statements read:web read:weather -->

| Load 100,000 statements | Web pages | Weather data |
|---|--:|--:|
| **`lekton`** | **89&nbsp;ms** | **77&nbsp;ms** |
| `sophia` 0.10.0 | 510&nbsp;ms | 543&nbsp;ms |
| `oxrdf` 0.3.6 | 760&nbsp;ms | 879&nbsp;ms |

<!-- /table -->

<!-- table: short For_one_web_page hash:web:Hash compare:web:Compare_two_copies -->

| For one web page | Hash | Compare two copies |
|---|--:|--:|
| **`lekton`** | **111&nbsp;µs** | **65&nbsp;µs** |
| `sophia` 0.10.0 | 190&nbsp;µs | 391&nbsp;µs |
| `oxrdf` 0.3.6 | 258&nbsp;µs | 356&nbsp;µs |
| `rdf-canon` 0.15.3 | 328&nbsp;µs | – |

<!-- /table -->

<!-- table: short In_memory find:web:Find_an_object write:web:Write_100,000_statements -->

| In memory | Find an object | Write 100,000 statements |
|---|--:|--:|
| **`lekton`** | **1,286&nbsp;ns** | 35&nbsp;ms |
| `sophia` 0.10.0 | 1,992&nbsp;ns | **32&nbsp;ms** |
| `oxrdf` 0.3.6 | 5,482&nbsp;ns | 92&nbsp;ms |

<!-- /table -->

The web pages are about mountains and use schema.org. Those in the second table have 17 statements on average, and their time includes reading the text. The weather data comes from sensors on a building site. `oxrdf` reads and writes with `oxttl` 0.2.6, and `rdf-canon` only makes the canonical form. All of them load the same statements and calculate the same hashes.

`sophia` writes faster than `lekton`. It takes 9% less time for the web pages, and 26% less for the weather data. On an Apple M3 Max, the lowest time in each column belongs to the same crate, and `lekton` loads the data 7 to 13 times as fast as the others.

The program behind these tables isn't in the repository.

### What makes it fast

RDF repeats itself. In the web pages, 42% of the terms are the same as in the statement before, and only 16% are new. In the weather data, less than 1% are new. `lekton` is built for that.

- If a term is the same as in the statement before, `lekton` only compares the text. It doesn't check or look up the term again.
- Each different term is stored once, and a statement is four small numbers. Comparing two terms means comparing two numbers.
- `parse` first collects all statements, and then sorts them for each index. That takes less time than adding them one by one.
- SIMD instructions look at 16 bytes at once to find the end of an IRI or a string.

## Community

- Ask questions in [discussions](https://github.com/mskvarc/lekton/discussions).
- Report bugs and suggest features in [issues](https://github.com/mskvarc/lekton/issues). If something is slower than it should be, that belongs there too.
- [Contributing](https://github.com/mskvarc/lekton/blob/main/CONTRIBUTING.md) covers the setup and the checks that a pull request has to pass.
- Please report security problems privately, as the [security policy](https://github.com/mskvarc/lekton/blob/main/SECURITY.md) explains.

Everyone here follows the [Code of Conduct](https://github.com/mskvarc/lekton/blob/main/CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](https://github.com/mskvarc/lekton/blob/main/LICENSE-APACHE.md) or the [MIT licence](https://github.com/mskvarc/lekton/blob/main/LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
