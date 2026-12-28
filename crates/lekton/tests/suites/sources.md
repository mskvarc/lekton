# Sources of the suites

The W3C suites are copies of the upstream files at the commit named here. Each is distributed under both the W3C Test Suite License and the W3C 3-clause BSD License, and each folder keeps the licence file of its repository. The files are not edited.

| Folder | Cases | Address | Commit | Path upstream |
| --- | --- | --- | --- | --- |
| `rdf-n-quads` | 87 | <https://github.com/w3c/rdf-tests> | `d50a26826f57e04c356d5c30f47fc03125d2a370` | `rdf/rdf11/rdf-n-quads` |
| `rdf-n-triples` | 70 | <https://github.com/w3c/rdf-tests> | `d50a26826f57e04c356d5c30f47fc03125d2a370` | `rdf/rdf11/rdf-n-triples` |
| `rdf-canon` | 86 | <https://github.com/w3c/rdf-canon> | `5ffaaa13c0e19a2a2f9e60d0ecd9efaf3edab633` | `tests` |
| `json-ld-toRdf` | 467 | <https://github.com/w3c/json-ld-api> | `ffdb326121ea89b7b8280e76a5caea923834bcef` | `tests` |

A case is one entry of the manifest. The N-Quads and N-Triples folders hold two files that no manifest entry names, `literal_true` and `literal_false`. From `json-ld-toRdf` upstream, the copy holds `toRdf/`, `toRdf-manifest.jsonld`, `context.jsonld` and `expand/er56-in.jsonld`, which one entry of the manifest reads. The cases `t0118` and `te075` need generalized RDF.

## Grammars

`grammar/n-quads.ebnf` and `grammar/n-triples.ebnf` hold the productions of the grammars in RDF 1.1 N-Quads section 4 and RDF 1.1 N-Triples section 7, from the W3C Recommendations of 25 February 2014 at <https://www.w3.org/TR/2014/REC-n-quads-20140225/> and <https://www.w3.org/TR/2014/REC-n-triples-20140225/>, under the W3C Document License. Each line is one row of the table there, with its number, its name and its expression. The text is not changed, and entry 30 of the RDF 1.1 errata, which concerns `PN_CHARS_U`, is applied by the code that reads the files.

## Isomorphism pairs

`isomorphism/isomorphic` and `isomorphism/distinct` hold pairs of N-Quads documents, `<name>-a.nq` and `<name>-b.nq`, and the folder is the verdict. They come from the isomorphism tests of the `rdfx` crate, which is licensed under MIT or Apache-2.0.

| Prefix | Cases it comes from |
| --- | --- |
| `random-a`, `random-b` | two sets of random graphs with their blank nodes relabelled |
| `extra-quad-a` | the same kind of pair, where one side has one more statement |
| `ground` | hand written graphs without blank nodes, or with ground statements that differ |
| `anonymous` | hand written graphs in which every node is blank |

Many of these graphs have a blank node as a predicate, which RDF 1.1 does not allow. Such a statement `s p o` is written as three statements about a new blank node, with the predicates `<http://example.com/subject>`, `<http://example.com/predicate>` and `<http://example.com/object>`. An isomorphism maps blank predicates to blank predicates and only the new nodes use these three predicates, so the verdict is the same as for the original graphs. Identical pairs are kept once.

## Canonical form

`canonical-form` holds the tests of canonical N-Triples and canonical N-Quads from <https://github.com/w3c/rdf-tests> at commit `d50a26826f57e04c356d5c30f47fc03125d2a370`, folders `rdf/rdf12/rdf-n-triples/c14n` and `rdf/rdf12/rdf-n-quads/c14n`, under the two W3C licences named above. The files are not edited. `cases.tsv` names the input and the expected output of each case.

## Canonicalization vectors

`data-integrity` holds canonical N-Quads and their published hashes from the test vectors of three W3C specifications, under the W3C Software and Document License. Each folder keeps the licence file of its repository.

| Folder | Address | Commit |
| --- | --- | --- |
| `data-integrity/vc-di-eddsa` | <https://github.com/w3c/vc-di-eddsa> | `07cb4c563ede1ab4bbffeaeb3d233f9845beae11` |
| `data-integrity/vc-di-ecdsa` | <https://github.com/w3c/vc-di-ecdsa> | `ffa5f74f88f3ba50fcbd11f7bbd358ba5c804ae6` |
| `data-integrity/vc-di-bbs` | <https://github.com/w3c/vc-di-bbs> | `9cfa2e26d12be9967342a65957e52edefc05f1d2` |

A file `<name>.nq` is the upstream `<name>.txt` without a change, and `<name>.hash` is the hash that upstream has beside it in hexadecimal digits. `data-integrity/selective` holds the lines of `addBaseDocCanon.json` as `<name>-c14n.nq` and those of `addBaseDocHMACCanon.json` as `<name>-hmac.nq`, which is the same dataset with other labels. The name begins with that of the repository. The hash function inside RDFC-1.0 is SHA-384 for the P-384 cryptosuites, SHA-512 for those of P-521 and SHA-256 for all others.

`urdna2015` holds 45 tests of the forerunner of RDFC-1.0 from <https://github.com/json-ld/normalization> at commit `fbcfce5730bf2726c131a84d06ffb686a190a969`, under the two W3C licences named above, which the head of the manifest states. They are the tests whose input is not in `rdf-canon`. `test060` is left out, because it expects a tab, a backspace and a form feed without an escape, which RDFC-1.0 appendix A escapes. The files are not edited, and the manifest lists all tests of upstream.

`oxigraph-canon` holds the canonicalization test of `testsuite/oxigraph-tests` from <https://github.com/oxigraph/oxigraph> at commit `9f49c7989088bebb67ed9e2bc6c1a819cd591401`, which is licensed under MIT or Apache-2.0. The files are not edited.

`canonical-hashes/datasets.nq` holds 1,243 datasets that were made for this repository, each after a line with its hash and its name. `tests/oracles/languages/make-datasets.py` makes them, and `tests/oracles/languages/make-hashes.sh` writes the file with the SHA-256 of the canonical form that implementations of RDFC-1.0 in three other languages give. A dataset is in the file if at least two of them give the same hash. That leaves out a few that are too much work for two of them and a few on which all three differ.

## Syntax cases

`oxigraph-syntax` holds the N-Triples and N-Quads files of `testsuite/oxigraph-tests` from <https://github.com/oxigraph/oxigraph> at commit `9f49c7989088bebb67ed9e2bc6c1a819cd591401`, which is licensed under MIT or Apache-2.0. The files are not edited. `cases.tsv` gives the verdict that follows from the upstream manifest, and a case of a negative or recovery test is one that a strict parser refuses.

`rdf12-syntax` holds the syntax tests of RDF 1.2 N-Triples and N-Quads from <https://github.com/w3c/rdf-tests> at commit `d50a26826f57e04c356d5c30f47fc03125d2a370`, folders `rdf/rdf12/rdf-n-triples/syntax` and `rdf/rdf12/rdf-n-quads/syntax`, under the two W3C licences named above. The files are not edited. `cases.tsv` says `rdf12` for a text that is valid in RDF 1.2 alone and `reject` for one that is not valid there either, as the upstream manifest has it.

## Expected results of evaluation tests

`extra-valid` holds the expected N-Triples and N-Quads results of the RDF 1.1 Turtle, TriG and RDF/XML tests from <https://github.com/w3c/rdf-tests> at commit `d50a26826f57e04c356d5c30f47fc03125d2a370`, folders `rdf/rdf11/rdf-turtle`, `rdf/rdf11/rdf-trig` and `rdf/rdf11/rdf-xml`, under the two W3C licences named above. Results that use syntax of RDF 1.2 are left out. The contents are not edited. A file of `rdf-xml` carries the name of its upstream folder before two hyphens, because several folders use the same file name.

## Graphs of rdf-isomorphic

`rdf-isomorphic` holds the test graphs of <https://github.com/ruby-rdf/rdf-isomorphic> at commit `6add041cd0be0ff402285282d7bd4c784e2c89d2`, which is in the public domain under the Unlicense. The files are not edited, and the folder is the verdict.

## NGSI-LD

`ngsi-ld/ngsi-ld-core-context-v1.7.jsonld` is the JSON-LD context of the NGSI-LD API from <https://forge.etsi.org/rep/data/ngsi-ld-openapi> at commit `d4cdb9a61218898f237f2b960ab2c4691fe06b9d`, folder `coreContext`, under the BSD 3-Clause licence in `ngsi-ld/LICENSE`. The file is not edited. The entities in `ngsi-ld/entities` were written for this repository.

## Skipped cases

`json-ld-toRdf-skips.tsv` lists the cases of the toRdf suite that a run may skip, one per line, as an id, a tab and the reason. A run of another suite skips nothing.
