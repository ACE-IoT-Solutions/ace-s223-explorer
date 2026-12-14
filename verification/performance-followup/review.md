# Performance follow-up

This follow-up implements the next two performance recommendations: preserve valid physics through layout edits, and generate the active workspace layer before evaluating unused consumers. Native Rust owns geometry equivalence, dependencies, coverage and provenance. The browser schedules requests and keeps not-yet-evaluated layers explicitly pending.

## Changes

A geometry edit and its Undo/Redo preserve active and completed physical runs. Semantic changes, request changes and explicit Run retain fresh execution. Stop and reset remain respected by automatic workspace updates. The final native editor response checks equivalence after generated-control refresh; retained RDF and arbitrary values are never stripped by a recursive field-name rule. Translation also preserves absent optional collections instead of materializing an empty System list.

HMI generation requests the scene, Analytics and RDF. Brick, control generation and static simulation admission wait until requested. Native dependencies accumulate only for the exact dataset and hint strings. Full exports and baseline evidence still complete every consumer. Deletion requests full native generation and waits for that check before enabling confirmation; unavailable layer uses are reported explicitly. Pending layers show no evaluated coverage or false claim of having no uses.

## Verification

The complete Rust gate passes 575 tests with eight manual tests ignored. All 63 frontend tests pass. Actual browser probes preserve an active physical run through a geometry edit, start a fresh run after a semantic rename, defer physics for RDF/Brick navigation, and complete deletion-impact lineage before confirmation. All 13 workspace and five lesson browser regressions pass on the final binary. Required reference and branched native/WASM checks pass against the preserved native baseline, including complete trace/artifact parity and conservation. Requested HMI generation leaves Brick, Simulation, Control and Guideline 36 explicitly pending; accumulated artifacts and baseline stages equal the full export. Before/after documents, diagnostics, semantic metadata and every asserted/inferred/model/report/named RDF graph agree, with literal lexical forms retained.

Deferred view construction exposed a selected-point focus problem. The Brick camera now waits for its actual viewport and centers the selected SVG record, then reveals it within the layer scroller. The existing cross-layer selection regression passes. Deletion now opens its dialog immediately while checking uses and keeps confirmation disabled until the check finishes.


- [Native gate](rust-gate-final.log), [frontend tests](frontend-tests-final.log), [build and visual/domain boundaries](build-web-final.log).
- [Workspace browser run](browser-tests-final.log), [lesson browser run](learning-browser-tests-final.log), [active-run probe](active-edit.json), [static/deletion probe](static-navigation.json).
- [Reference WASM/native parity](wasm/reference.json), [branched full-trace parity](wasm/branched.json), [requested/full/stages WASM equality](wasm-demand.json).
- [Semantic proof](compile-parity.json), [named-dataset proof](dataset-parity.json). Reproduce with `.venv/bin/python verification/performance-followup/check-parity.py`.

The equivalence regressions retain arbitrary values named `layout`, raw retained RDF lexical distinctions and signed-zero real parameters. No mathematical model, controller, numerical timestep or output sample was simplified.

## Local browser observations

Three fresh-browser runs per build were alternated on the same two-zone model. The earlier performance build is the baseline. Our compilation, solver probes and other browser suites were idle during these measurements. External load remained present: one-minute load ranged from 58.15 to 116.54 on 14 CPUs. These are local sample medians, not a production speed guarantee.

| Milestone | Earlier build | Follow-up |
| --- | ---: | ---: |
| First visible model | 0.59 s | 0.55 s |
| Model checks complete | 3.90 s | 3.86 s |
| First HMI | 9.24 s | 8.26 s |
| First sampled reading | 23.45 s | 22.71 s |

The geometry-edit comparison is one separate interaction per build after completed physics. Changing Layout X by 24 previously caused one physical rerun and took 17.43 s to return fresh results. The candidate returned refreshed views in 3.62 s with zero physical reruns. Its Undo and Redo also caused zero physical reruns and retained the exact physical result. The native model and generated views update throughout; results are reused only after Rust establishes execution equivalence.

[All six traces](summary.json) record every worker operation, actual binary identities, errors, transfer headers and host load. The first sampled reading is an actual solver sample, distinct from a completed physical trace. [Geometry/history evidence](candidate-1.json), [active-run and semantic-change evidence](active-edit.json), [RDF/Brick and deletion evidence](static-navigation.json).

The module is 37,150,888 bytes, with a measured gzip size of 6,582,368 bytes. Local preview transfers were uncompressed. The candidate is [localhost:4191](http://127.0.0.1:4191/); the earlier performance build remains at [localhost:4190](http://127.0.0.1:4190/). The exact source and binary identities are in [source.json](source.json). Nothing was deployed.

## Remaining performance work

The few-second HMI goal remains open. This change defers real consumers and avoids redundant physical runs; it does not weaken validation or simplify the plant/control equations. The remaining cost needs separate attribution, including HMI/Analytics manifest preparation, native allocation peaks and the second worker's cold model setup. Production compression and cold-network behavior have not been measured here. The separate seventh-pass functional/content review findings remain open.


## Reproduction and review

Run the standard native gate with `RUSTUP_TOOLCHAIN=1.85.0 sh scripts/check-rust.sh`, and frontend checks with `npm test --prefix web`. Browser configurations are `web/playwright.performance-followup.config.ts` and its learning companion. `run-wasm-checks.mjs` redirects the required parity checks into this directory, preserving earlier receipts; the native baseline binary identity is recorded in `source.json`. `wasm-demand-probe.mjs` verifies actual WASM requested/full/stages equality, and `startup-batch.mjs` alternates fresh browser measurements against the two separate previews. Scripts and changed source hashes are retained in `source.json`.

The plan checkpoint links this report without closing the remaining HMI target or the separate seventh-pass review findings. Earlier frozen bundles and the previews on ports 4183 and 4190 remain available. Code indexing completed after the implementation changes: [index receipt](ccc-index.log).
