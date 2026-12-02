# SHACL candidate engine spike

The [Shifty upstream](https://github.com/gtfierro/shifty) offers Rust crates and a
WASM frontend. The pinned Open223 models repository currently uses its Python
interface for inference and validation. This motivates a candidate, not automatic
trust in its conformance.

`verification/spikes/shifty-engine/` is an isolated, non-production Cargo workspace
using `shifty-engine = 0.6.0` with unsupported-feature policy explicitly `Error`,
inference enabled, and graph mode `UnionAll` to match the independent oracle's
data/ontology union. It does not modify the main workspace's Rust 1.85 baseline.

Verified native positive/negative cases and actual Node WebAssembly execution.
The full 141,913-triple pinned ontology closure loads and runs the published
Open223 VAV model: 44 inferred triples, with retained findings in the report. Those findings have not
yet been compared with the independent full-closure reference run. A published
example returning nonconformant is not a failed engine by itself, nor evidence
that the engine agrees with the standard.

The live measured size and timing summary is in `shifty-spike-runtime.json`;
generated RDF artifacts preserve its report and inferred triples for comparison.
The production portal still uses structural project checks only.

## Reproduction

```sh
CARGO_TARGET_DIR=target/shifty-spike cargo test --manifest-path verification/spikes/shifty-engine/Cargo.toml --locked
```

Build this isolated crate with `wasm-pack --target nodejs`, sending its package
output to `target/shifty-spike/pkg`. As with the main build helper, use the rustup
compiler directory in PATH and its `lib` directory in `DYLD_LIBRARY_PATH` on macOS.
Export the graph returned by `scripts/reference_validator.py::load_closure` as
Turtle to `target/shifty-spike/closure.ttl`, then run:

```sh
node scripts/check-shifty-spike.cjs
```

## Remaining gate

Every published `shifty-engine` version checked (0.1.5, 0.2.0, 0.3.0, 0.4.0,
0.5.0, 0.6.0) depends on Oxigraph 0.5.x. Its declared dependency minimum of 1.87
does not prove the engine's own minimum. Engine 0.6.0 failed actual Rust 1.88 and
1.90 checks on `atomic_try_update`; its successful WASM build used Rust 1.99.
An isolated 0.5.1 probe in `verification/spikes/shifty-051/` passed native tests
and a WASM release build using **Rust 1.88**. The initial native attempt's doc tests
failed because Homebrew rustdoc differed from RUSTC; rerunning with both RUSTC and
RUSTDOC set to 1.88 passed. No compiler downgrade of dependencies was forced.

`node scripts/check-shifty-spike.cjs 0.5.1` exercises this candidate and records
`shifty-051-spike-runtime.json`. Both candidates reported the same counts, but a
direct report-graph isomorphism check failed. Investigation found omitted complex
path metadata in 0.5.1's serializer; the isolated wrapper now copies the original
SHACL path closure from compiled shapes, with a native RDF-structure test.
Resolved actionable findings match the independent data-focus reference (11/11).
Anonymous witness-node sharing is not treated as a semantic difference.
Their cold and warm full-union report timings are recorded;
the current roughly five-second full-union report exceeds the proposed two-second
gate for that broader ontology-metadata audit. The model-focus profile still loads
and reads the entire ontology but selects model data foci; it measured roughly
0.5 seconds preparation and 0.18–0.32 seconds validation in actual WASM. See
`shifty-051-data-spike-runtime.json`. This profile matches the independent
all-shapes/named-model focus scope, not a smaller root-only shape selection.

The user has been asked whether to adopt the **verified 1.88 + engine 0.5.1**
combination instead of the plan's 1.85 convention. The earlier 1.87 suggestion was
premature and corrected. Production integration waits for that answer. Independent
published-model comparison, complete report/inference comparison, strict handling
of all official shapes and real browser budget checks remain required.
