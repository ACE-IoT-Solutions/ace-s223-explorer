# Physical AHU and Brick overlay release — 2026-12-03

Published and verified: [ACE S223 Explorer](https://ace-iot-solutions.github.io/ace-s223-explorer/).
Source: `cc15ce2009b2ca3a9ce146d745a02e1201fbe4e3` on `deploy`.
The [complete release workflow](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/actions/runs/47133240635)
passed build, verification and Pages deployment. Subsequent evidence-only commits
do not change the published code.

Brick overlays follow draft geometry while dragging and remain visible across
release, artifact regeneration, undo and redo. They retain the last valid same-project
projection while the revision-guarded Rust generator refreshes. The default physical
`s223:AirHandlingUnit` contains its components via `contains`, with `mapsTo` boundary
ports and no duplicate adjacent aggregate card. Physical VAV containment and
separately authored logical Systems remain supported. The learning workflow now has
aligned, connected author/compile/generate steps with readable mobile labels.

| Gate | Evidence |
| --- | --- |
| Rust 1.85 | 126 workspace tests, formatting, dependency direction, generated types and wasm32 pass locally and in release CI. [Local log](physical-release-rust.log), [release log](physical-release-ci-build.log). |
| Actual WASM | Reference and branched native/artifact/simulation parity pass. [Reference](physical-wasm-runtime.json), [branch](a9-wasm-parity.json). |
| Release startup and size | Cold 1,415 ms / warm 398 ms; 3,629,694 gzip bytes. [Release runtime](physical-release-ci-runtime.json). Hosted browser cold 859 ms / warm 294 ms. [Hosted runtime](release-live-browser-runtime.json). |
| Independent semantics | Full 141,904-triple source closure matches Jena. Twelve complete asserted/inferred graph and finding comparisons pass. Physical defaults infer 236/428 triples with zero findings. [Hierarchy](physical-ahu-hierarchy.md), [comparisons](physical-reference-equivalence.log), [closure](bulk-closure-jena.json). |
| Browser flows | 40 development, 39 production and 39 hosted checks pass. One development-only retry fixture is skipped in production/live. Includes Brick during drag/release/regeneration/undo/redo, physical containment, mapped/nested ports, stable camera, grid, logical Systems, lessons/labs, accessibility, persistence, exports and simulation. [Development](physical-web-development.log), [production](physical-web-production.log), [hosted](release-live-browser.log). |
| Learning | 10 lessons, 63 terms, 5 labs, 93 reviewed questions, bank 5; 33 unit/content/editing/receiver checks pass. [Content evidence](c-learning-content.md), [units](physical-web-units.log). |
| Diagram | Connected steps, desktop/mobile geometry within 1 px, no overflow. [Measurements](workflow-geometry.json), [desktop](workflow-1440.png), [mobile](workflow-390.png). |
| Receiver | Existing 1.2.0 bound-workbook receiver and sole `spreadsheets.currentonly` scope preserved. Published client endpoint matches its repository secret; hosted retry returned readable matching `duplicate:true`, adding zero rows. [Hosted proof](receiver-hosted-origin.json), [initial delivery](receiver-live-delivery.json). |
| Assets | Seven HTTPS assets return 200; hosted WASM matches the successful release build exactly. [HTTP/hash evidence](release-live-http.json). |
| Modelica | pymoca 0.9.3 parses one/two controller exports and checks bindings. [Reference](physical-modelica-reference.log), [branch](physical-modelica-branched.log). External Buildings execution is not claimed. |

## Remaining standalone CI timing failure

The source commit's separate [core workflow](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/actions/runs/47133240628)
passed native checks but failed its unchanged two-second cold WASM limit on both
attempts: 2,231 ms and 2,419 ms (warm 647/693 ms). These remain failures; the limit
was neither waived nor changed. [Initial log](physical-source-ci-initial-timing-failure.log),
[retry log](physical-source-ci-retry-timing-failure.log). The same source's full
release workflow passed that gate at 1,415 ms and all correctness/browser gates.
The separate startup failure remains open; this record does not claim all CI is green.

[Hosted manifest](release-live.json) records the deployed source and outcomes;
[local manifest](release-local.json) records local measurements. Prior logical-System
release records are archived as `system-stage-release*`; immutable semantic corpora
remain available. Existing saved projects are preserved: use **Load reference** to
load the new physical default model after refreshing the portal.

Supported equipment, equations and boundaries are documented in the
[runtime contract](../contracts/runtime-api.md), [semantic profile](../contracts/semantic-validation.md),
and packaged model-basis page. These checks do not establish universal certification
or calibrated building performance.
