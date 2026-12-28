# Sources of the corpus

`fetch.sh` downloads these files into the directory that `LEKTON_CORPUS` names. They take about 140 MB and 1 GB when they are unpacked, which the tests do in memory. None of them is in the repository. Each source comes from a fixed release or commit, and the script checks it against a digest.

## Test files of other libraries

| Directory | Address | Licence | Files |
| --- | --- | --- | --- |
| `jena` | <https://github.com/apache/jena> | Apache-2.0 | N-Triples and N-Quads that are not copies of the W3C tests |
| `raptor` | <https://github.com/dajobe/raptor> | LGPL-2.1, GPL-2.0 or Apache-2.0 | every N-Triples and N-Quads file of the tests, and pairs of graphs with a verdict |
| `rdf-tests` | <https://github.com/w3c/rdf-tests> | W3C Test Suite License and W3C 3-clause BSD License | every N-Triples and N-Quads file, those of RDF 1.2 included |
| `rdf4j` | <https://github.com/eclipse-rdf4j/rdf4j> | EDL-1.0 | N-Triples and N-Quads that are not copies of the W3C tests |
| `rdflib` | <https://github.com/RDFLib/rdflib> | BSD-3-Clause | every N-Triples and N-Quads file of the tests |
| `serd` | <https://github.com/drobilla/serd> | ISC | every N-Triples and N-Quads file of the tests, whose folders say which are valid |

## Real data

The directories that begin with `river-` hold the first 10,000 messages of the datasets of RiverBench, <https://w3id.org/riverbench>, as N-Triples or N-Quads. Each dataset has a licence of its own, which its repository below <https://github.com/RiverBench> states. A line `MESSAGE` stands between two messages.

The directories that begin with `web-` hold what web pages say about lakes, mountains and rivers with the vocabulary of schema.org, as N-Quads. They are subsets of the extraction of December 2024 by Web Data Commons, <https://webdatacommons.org/structureddata/>, under the terms of use of Common Crawl.

`schema-org` holds releases of the vocabulary of schema.org from <https://github.com/schemaorg/schemaorg>, under CC BY-SA 3.0.

## Graphs

The directories that begin with `graphs-` hold families of graphs that programs for graph isomorphism are measured with, in the format DIMACS, from <https://users.aalto.fi/~tjunttil/bliss/benchmarks.html>. No licence is stated.

`strongly-regular` and `small-graphs` hold every strongly regular graph with certain numbers and every graph with seven or eight nodes, in the format graph6, from <https://users.cecs.anu.edu.au/~bdm/data/>, under CC BY 4.0. No two graphs of a file are isomorphic.

## Changing the corpus

After a change to the list in `fetch.sh`, a run reports the sources whose digest does not match. The digest of a directory is that of the function `digest` in the script.
