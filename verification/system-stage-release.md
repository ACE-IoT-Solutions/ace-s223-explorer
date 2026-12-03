# Release acceptance — 2026-12-02

Published and verified: [ACE S223 Explorer](https://ace-iot-solutions.github.io/ace-s223-explorer/).
All three workstreams and the requested hosted learning portal are complete within
the declared semantic and physical scope.

Source commit: `50f60448e0e411164ab24b6e42ca8bd3a20abb42` on `deploy`.
The [full release workflow](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/actions/runs/47001157631)
passed its build and Pages publication jobs. The publication commit's
[core CI](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/actions/runs/47001102082)
also passed. Subsequent evidence-only commits do not change the published code.

| Gate | Verified evidence |
| --- | --- |
| Rust 1.85 | 123 tests, formatting, dependency direction, generated TypeScript drift and WASM target checks pass. [Native log](system-release-rust.log), [release CI](release-ci-build.log). |
| Actual WASM | System-only reference and branched models match native artifacts and property/node/edge/controller traces; volume mutations change equations. [Reference](system-wasm-runtime.json), [branched](a9-wasm-parity.json). |
| Size and startup | Release CI: cold 1,614 ms / warm 435 ms; 3,624,599 gzip bytes. Hosted Chromium worker: cold 886 ms / warm 285 ms. [CI runtime](release-ci-runtime.json), [hosted runtime](release-live-browser-runtime.json). |
| Independent semantics | All 141,904 source triples match Jena. Twelve exact asserted/inferred graph and finding comparisons pass across the reference, branched model and three published models. Final default models infer 223/415 triples with zero findings. [Source closure](bulk-closure-jena.json), [comparisons](system-reference-equivalence.log), [System hierarchy](system-hierarchy.md). |
| Browser flows | 34 development, 33 production and 33 hosted checks pass: System/member authoring, group drag/undo, boundary continuity, four-port coil attachment, continuous grid, six lab regressions, keyboard/mobile/automated accessibility, persistence, exports and real simulation bindings. One development-only wrong-acknowledgement/retry fixture is skipped in production/live. [Development](system-web-development.log), [production](system-web-production.log), [hosted](release-live-browser.log). |
| Learning | 10 lessons, 63 terms, 5 labs, 93 independently reviewed questions, bank 4; all 24 unit/content/receiver/geometry/editing checks pass. [Content evidence](c-learning-content.md), [CI log](release-ci-build.log). |
| Receiver | Receiver 1.2.0 uses the bound workbook and only `spreadsheets.currentonly`. Initial actual browser submission and retry succeeded. The hosted client uses the exact configured endpoint; its hosted-origin retry returned readable matching `duplicate:true`, creating no additional rows. [Initial delivery](receiver-live-delivery.json), [hosted origin](receiver-hosted-origin.json). |
| Published assets | HTTPS, worker, WASM, capabilities, source-basis page and agent metadata return 200. Hosted WASM exactly matches the release CI module. [HTTP and hash checks](release-live-http.json). |
| Modelica | pymoca 0.9.3 parses both programs and verifies one/two controller instances and bindings. [Reference](system-modelica-reference.log), [branched](system-modelica-branched.log). External Buildings-library execution is not claimed. |

[Hosted manifest](release-live.json) records the source commit, CI run, module hash
and proof files. [Local manifest](release-local.json) records local inputs and
measurements. Historical spikes and initially failed gates remain labeled by stage.

The AHU is a logical `s223:System` containing its actual Equipment/Junction members.
There is no separate aggregate AHU Equipment asset in the defaults. Boundary
interfaces retain member-port identity. Physical assemblies remain supported as
a separate pattern. The endpoint is stored as repository secret
`QUIZ_RESULTS_ENDPOINT`, with `QUIZ_RESULTS_MODE=remote`. Functional browser tests
intercept result POSTs; the hosted receiver probe reused the existing synthetic
session, so it added no workbook rows.

Supported components, equations and boundaries are documented in the
[runtime contract](../contracts/runtime-api.md),
[semantic profile](../contracts/semantic-validation.md), and packaged model-basis
page. These checks do not establish universal standards certification or calibrated
building performance.
