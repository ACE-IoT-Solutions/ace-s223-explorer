# Rust 1.85 compatibility candidate

Decision: preserve the workplan's Rust 1.85 baseline. No compiler upgrade is
needed. This candidate remains isolated until review and production integration.

The isolated workspace is `spikes/shifty-msrv185`. It uses Shifty 0.5.1 and
Oxigraph 0.5.11. Fifteen local crates retain their upstream source and licenses;
`vendor-provenance.json` pins versions, original crate checksums, source commits,
and modified files. Nine crates have only their declared MSRV changed, after
their source compiled successfully under the actual compiler. Upstream license
texts are restored from each recorded repository revision (the crate packages
omit those workspace-root files).

Changes are limited to compatibility:

- Rewrite let chains as nested conditions with the same evaluation order.
  Two successful SPARQL function substitutions continue their enclosing loops;
  the original fallback still runs for every other case. The conditional
  negated-shape witness uses a lazy Option expression to preserve short circuiting.
- Replace precise-capture trait iterator returns with boxed iterators retaining
  the original dataset lifetime. Update the three corresponding implementors.
  No unsafe code, lifetime extension, or eager materialization is introduced.
- Replace one positive-constant `is_multiple_of` call with remainder equality.
- Pin the permitted SHA1/SHA2/MD5 dependency ranges to their compatible 0.10
  releases. Their newer 0.11 releases use library features newer than 1.85.

The first `--ignore-rust-version` logs are diagnostic inventories only. Passing
evidence uses normal Cargo and wasm-pack with actual Rust 1.85.0, matching
rustdoc, no unstable flags, and no metadata bypass:

- Wrapper native tests: 2 passed (`msrv185-normal-test.log`).
- Upstream library tests on 1.85: algebra 49, engine 215, optimizer 69,
  parser 36, SPARQL evaluator 11; **380 passed**
  (`msrv185-upstream-selected-tests.log`).
- Oxigraph library tests: 9 passed on Rust 1.99, no default features
  (`oxigraph-backport-upstream-tests.log`). Its development-only dependency
  resolution requires newer compilers; this is not claimed as a 1.85 test.
  The actual production feature set compiles on 1.85 native and WASM.
- Release WASM: actual 1.85 wasm-pack build, 4,711,626 raw / 1,527,819 gzip bytes
  (`msrv185-wasm-build.log`).
- Corrected portal snapshot: all 238 inferred triples isomorphic to independent
  TopBraid/Jena; zero findings agree. Validation 476/310/295 ms after 572 ms
  preparation, actual Node WebAssembly.
- Published Open223 model: all 44 inferred triples isomorphic to TopBraid;
  11 actionable report findings match independent all-shapes pySHACL, including
  resolved paths, values, severities, components, and messages.

Run the candidate with `node scripts/check-shifty-spike.cjs 0.5.1-msrv185 data`.
Pass a corpus path as the fourth argument for immutable portal snapshots.
Comparison scripts check graph isomorphism and actual findings, not only counts.

Production review must inspect the compatibility diff, preserve exact crypto
pins and licenses, exclude third-party source from authored-file formatting/size
rules, and rerun actual native/WASM corpora after integration. A successful
candidate does not implement production `s223-shacl` or justify universal SHACL
conformance. Production reports still need explicit failure handling, a stated
model-focus scope, inference termination handling, typed diagnostics, CLI/browser
integration, and measured combined module budgets.
