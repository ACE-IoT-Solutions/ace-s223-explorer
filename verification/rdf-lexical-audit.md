# RDF term preservation audit

The B2 baseline's actual WebAssembly import collapses two distinct integer
literal terms (`"01"^^xsd:integer` and `"1"^^xsd:integer`) into one canonicalized
triple. It also rewrites decimal lexical forms. The original numerical-value
roundtrip test does not detect this loss. Exact reproducer and module hash are
in `rdf-lexical-reproducer.json`.

[RDF 1.1 literal term equality](https://www.w3.org/TR/rdf11-concepts/#dfn-literal-term-equality)
compares lexical form as well as datatype and language. Equal numerical values
therefore do not establish term-lossless interchange. A successful fix must
preserve both terms across Turtle/JSON-LD/TriG and distinguish them with SPARQL
`sameTerm`, while numerical comparison can still treat their values as equal.

The correction uses an exact Dataset as the RDF source and runs SPARQL directly
over it. Seven native Rust 1.85 tests pass, including exact term/cardinality
roundtrips through Turtle/TriG/JSON-LD, numeric equality versus `sameTerm`, named
graphs, atomic loading, separate blank-node scopes and independent snapshots.
See `rdf-lossless-tests.log`.

The production browser module also retains both terms and reimports them stably.
Independent Jena parsing confirms the two exported terms exactly; see
`rdf-lexical-runtime.json`. Turtle comma-list formatting is parsed as RDF rather
than counted as physical lines.
