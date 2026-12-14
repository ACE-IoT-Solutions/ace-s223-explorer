# B28 bounded native generation performance pass

The frozen sixth-pass full Guideline 36 model exposed repeated whole-model scans in Brick point ownership and context traversal. Every inverse relationship lookup visited all subjects and allocated their outgoing IRI lists. `brick-view::source::Model` now builds an exact named-node inverse index once. It preserves the previous lexical, unique subject ordering and the application union semantics. Literals and blank subjects remain excluded from inverse IRI relationships. This changes no admission, semantic validation, routing, measurement, or coverage policy.

An isolated release/native run on the same frozen input reduced Brick generation from **1,196,280 µs to 110,980 µs** (90.7%, 1.085 seconds saved). Compilation remained about 4.2 seconds and independent scene generation about 1.33 seconds. This is a measured native optimization; the browser few-second target still needs a fresh WASM rebuild and actual browser measurement.

`generation-before.json.gz` and `generation-after.json.gz` retain full output snapshots. Their Brick artifacts are exactly equal. All other generated artifacts are equal after normalizing only fresh SHACL-report blank-node identities and the existing unordered three-entry Simulation `addedContext` collection. The frozen input SHA-256 and all phase measurements are in `generation-performance.json`. Fifth-pass historical receipts were not touched.

Validation: all 39 Brick unit tests and its integration test passed. The new regression compares inverse results to the prior exact subject-scan behavior across named/default graphs, duplicate statements, RDF literals with matching lexical text, blank subjects, absent predicates, and subsequent graph mutation. Both isolated full-generation profile runs passed.

Reproduce using explicit Rust 1.85 `RUSTC` and `RUSTDOC`, `S223_PROFILE_DOCUMENT` set to the absolute `generation-perf-input.json` path, and a fresh absolute `S223_PROFILE_OUTPUT` destination:

```sh
cargo test --release --locked -p s223-wasm generation_profile_tests::frozen_generation_profile -- --ignored --nocapture
cargo test --release --locked -p brick-view
```

The harness is ignored in ordinary test runs and never writes an output unless an explicit destination is supplied.
