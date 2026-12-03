# Cold-start performance verification

The initial Linux Node 22.23.5 checks failed the unchanged 2,000 ms cold
validation budget (2,333 ms in checks; 3,110 ms in deploy). Native checks passed.
The complete first failure log is `ci-initial-cold-budget-failure.log`.

The first candidate enabled fat LTO and one codegen unit only in
`scripts/build-wasm.sh`, and replaces applicability-class metadata collection
with indexed graph lookups. The metadata remains an applicability indicator;
it does not select or filter validation shapes. Full source loading, compilation,
inference, validation, all severities, and report construction remain timed.
That candidate did not change vendor code or source parsing. Its subsequent
Linux run at commit `642510c` failed at 3,101 ms cold / 688 ms warm, despite the
local results below. It is not a release acceptance result.

The next candidate, commit `4254e71719dbef0d7cdc594c0df80df0de5acfb2`, adds
[build-validated complete source loading](official-source-artifact.md) and
additive bulk graph constructors. It retains all five pinned documents and the
full 141,904-triple source graph. Its fresh Linux run is
[46992568900](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/actions/runs/46992568900).
Both native and actual WASM jobs passed. Cold reference compilation/validation
took 1,374 ms, warm Turtle validation 393 ms, and initialization 37 ms; gzip
size was 3,573,143 bytes. Native artifact and simulation parity also passed.
[Runtime record](ci-bulk-runtime.json), [verbatim WASM job log](ci-bulk-wasm.log).
Final System fixtures and the hosted browser require their own acceptance
measurements.

## Historical LTO candidate: local evidence

Actual Rust 1.85 checks pass 105 tests, formatting, generated contract drift,
crate boundaries, and the WASM target (`cold-candidate-rust.log`). The new test
covers implicit class shapes reached through a custom superclass chain.

The final actual Node 22.23.5 module passes the existing full runtime gate:

| Measurement | Result |
| --- | ---: |
| Cold reference compile/validation | 1,411 ms |
| Warm Turtle validation | 324 ms |
| Raw module | 15,090,653 bytes |
| Gzip (existing check's default compression) | 3,214,099 bytes |

Module SHA-256:
`1ff957ce354aa4abe9c7b7a48e7ba82a98a90bb9d22b05d658c6d367c042eefd`.
See `cold-candidate-runtime.json` and `cold-candidate-wasm-build.log`.

Fresh-process Node 22 probes are reproducible with
`npx --yes --package=node@22.23.5 node verification/spikes/cold-benchmark.mjs <pkg> 5`.
Five optimized cold runs measured 1,349–1,490 ms; baseline runs measured
1,714–2,070 ms. Node 26 measured substantially faster baseline execution, so
Node 22 was used for the candidate. These are local measurements, not Linux CI
acceptance. One run during concurrent native compilation failed at 3,251 ms;
`cold-candidate-runtime-contention.log` preserves that result. The final full
proof ran sequentially without competing compilers.

## Semantic and simulation parity

`cold-candidate-equivalence.log` records exact RDF inference and finding-field
comparisons for all five models: reference 238/0, published A1 44/11,
A2 98/10, A11 119/16, and branched network 428/0 (inferred triples/findings).
Asserted reference and branched exports also match their immutable corpora.
The branched native/WASM simulation, per-property/controller outputs, volume
mutation, and conservation checks pass (`cold-candidate-branched.json`).
An independent Jena comparison of all five raw pinned ontology/import documents
against the candidate's compiled source also passes: all 141,904 triples are
isomorphic (`cold-candidate-closure-jena.json`).

Commands after `RUSTUP_TOOLCHAIN=1.85.0 scripts/build-wasm.sh`:

```sh
npx --yes --package=node@22.23.5 node scripts/check-wasm.mjs
npx --yes --package=node@22.23.5 node scripts/check-branched-wasm.mjs
npx --yes --package=node@22.23.5 node scripts/check-published-models.mjs
.venv/bin/python scripts/check-reference-equivalence.py
```

The isolated `spikes/cold-bulk` and `spikes/cold-source` experiments document
the phase improvements that informed the next candidate. Production now loads
the full build-generated artifact using additive bulk constructors for all six
dataset indexes; existing insertion and `FromIterator` behavior is unchanged.

Fresh Linux CI must still pass the original runtime budget before release.
