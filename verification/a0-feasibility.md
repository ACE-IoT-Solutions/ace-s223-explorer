# A0 production feasibility verdict

**GO for the declared pinned model-validation profile.** Production Rust 1.85 runs
official SHACL constraints and fixed-point rules in the actual browser WASM module.
This supersedes the initial [historical no-go spike](a0-rdf-shacl.md). It does not
claim universal SHACL conformance or physical verification.

The engine loads the pinned 223 ontology and all four offline imports; no shape
subset is selected to meet the timing budget. Model focus nodes use ontology-readable
`Union` evaluation. [The profile contract](../contracts/semantic-validation.md)
states graph scope, severity, applicability, failure and inference-limit policies.
The reviewed [Rust 1.85 compatibility port](msrv185-backport.md) and
[production vendor overlay](../vendor/README.md) retain upstream source provenance
and licenses. The production adapter caches prepared shapes.

The initial RDFLib inventory reports 141,913 triples. Independent Jena and the
candidate parser report 141,904 after RDF 1.1 plain/xsd:string equivalence removes
nine duplicate statements; see [count audit](closure-rdf11-count-audit.json).
The complete production source graph is [isomorphic to Jena's independent raw
Turtle/RDFXML union](production-closure-jena-native-comparison.json), not merely
equal in count. All original pinned documents remain present.

Actual production evidence:

- [WASM runtime gate](a4-wasm-runtime.json): reference has 238 inferred triples,
  complete/applicable/conforming report and zero findings; cold compilation and
  warm validation meet the 2-second budget; combined gzip stays below 10 MiB.
- [Portal inference](a4-reference-inference-comparison.json) and
  [published inference](a4-published-inference-comparison.json): all 238 and 44
  inferred triples respectively match independent TopBraid/Jena modulo blank nodes.
- [Published findings](a4-published-findings-comparison.json): all eleven actionable
  findings match independent pySHACL, retaining paths, values, components,
  severities, messages and multiplicity. Anonymous source-shape identity is outside
  this comparison; complete report RDF remains available.
- [Explicit Rust 1.85 gates](a4-rust-gates.log): 71 workspace tests, type drift,
  dependency direction, authored formatting and full WASM target check pass.
  The separate [packaged WASM build](a4-wasm-build.log) uses explicit compiler paths.
- [Development](a4-browser-dev.log) and [production](a4-browser-production.log)
  Chromium suites exercise real Rust workers, inferred editable roundtrip and
  read-only semantic findings/report download.

The engine rejects encountered unsupported features and named-graph semantic
inputs. Inference exhaustion at 128 passes or 100,000 new triples fails explicitly.
Tests cover a nonconverging IRI-producing rule and a finite 300-triple closure;
production bounds are not sized around the reference fixture.

RDF storage preserves numeric lexical forms and distinct terms rather than using
the value-canonicalizing Store as authority. Native and actual WASM regressions
cover the formerly collapsing `"01"`/`"1"` integer pair. No ontology/import dataset
is copied wholesale into user model exports.
