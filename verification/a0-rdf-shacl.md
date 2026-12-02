# A0 RDF / SHACL feasibility verdict

Historical first-spike result. Superseded by the verified
[production feasibility verdict](a0-feasibility.md); the text below records the
earlier implementation state.

**Verdict: NO-GO for claiming complete ASHRAE 223 SHACL validation or inference in WASM.**
The RDF and SPARQL foundation is viable; the required SHACL feature set has not passed.

## Evidence

- Pinned ontology: [`../ontology/223p.ttl`](../ontology/223p.ttl), with retrieval details and hash in [`../ontology/PROVENANCE.md`](../ontology/PROVENANCE.md).
- `s223-rdf` uses Oxigraph 0.4.11, which supports in-memory RDF, Turtle, JSON-LD, and SPARQL and declares Rust 1.75 MSRV. Oxigraph 0.5.x requires Rust 1.87, above this workspace's 1.85 MSRV.
- `cargo test -p s223-rdf` passed (2 tests): `pinned_ashrae_ontology_parses_with_af_rules` parses the full pinned ontology and queries it for SHACL SPARQL rules; `turtle_jsonld_and_sparql_smoke` covers Turtle input/output, JSON-LD round-trip, and a SPARQL SELECT query.
- `RUSTC="$(rustup which rustc)" cargo check -p s223-shacl --target wasm32-unknown-unknown` succeeds with the Rust 1.85 workspace and installed WASM target. This proves dependency compilation only; no wasm runtime behavior or binary-size budget has been measured.
- The ontology declares both `sh:TripleRule` and `sh:SPARQLRule` and imports QUDT 3.4.0 SHACL artifacts. The spike does not execute either rule kind, does not resolve imports as an ontology closure, and does not implement SHACL-SPARQL constraints.

## Decision and limits

Do not let downstream crates rely on this crate as a conforming validator or inference engine. The current `s223-shacl::coverage()` is an inventory, not an implementation: it reports zero implemented constraints. The unsupported inventory includes all SHACL-AF rules and SHACL-SPARQL constraints, plus several common Core constraints. This is a hard no-go until a later implementation executes reference model fixtures against a named reference validator and compares both reports and inferred triples.

The next spike must first demonstrate WASM-compatible validation and inference on an official/reference model, with test coverage for the complete set of S223 constraints used by that model, and report bytes and runtime. Candidate full validators need independent audit: the `shacl` crate 0.3.42 dependency graph includes rayon, stacker, and separate RDF types, so it is not accepted as WASM-compatible based on metadata alone.
