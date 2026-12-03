# Release acceptance — 2026-12-02

The System-only AHU semantic, numerical and learning source is verified. The
final backend passes Linux CI. Canvas and System inspector integration pass
development and receiver-configured production browser verification.
Hosted verification remains pending; a workflow file alone is not deployment
evidence. This record will include the final release commit, CI run and live checks.

| Gate | Current evidence |
| --- | --- |
| Rust 1.85 | 123 tests, formatting, dependency direction, generated TypeScript drift and the WASM target pass. [Native log](system-release-rust.log). |
| Actual WASM | System-only reference and branched models pass native parity for artifacts and every property/node/edge/controller sample; volume mutations change equations. [Reference](system-wasm-runtime.json), [branched](a9-wasm-parity.json). |
| Size and startup | Final System backend passes real Linux CI: cold 1,429 ms / warm 368 ms, 3,624,599 gzip bytes. Hosted browser measurements remain required. [CI runtime evidence](ci-system-runtime.json), [performance history](cold-performance.md). |
| Independent semantics | Complete 141,904-triple source closure isomorphic with Jena; asserted graphs match for the final reference/branched examples, and exact inferred graphs plus actionable findings match for both examples and three published models. [Source closure](bulk-closure-jena.json), [comparison log](system-reference-equivalence.log), [System model](system-hierarchy.md). |
| Browser flows | 34 development and 33 receiver-configured production checks pass, including group/member authoring, transformed drag/undo, boundary continuity, four-port coil attachment, continuous grid, six lab regressions, and live simulated System points. Production skips one development-only mocked retry scenario. POSTs are intercepted to avoid Sheet test rows. Cold/warm production worker RPC: 870/287 ms. [Development](system-web-development.log), [production](system-web-production.log), [browser runtime](system-browser-runtime.json). |
| Learning | 10 lessons, 63 terms, 5 labs, 93 reviewed questions, bank release 4; 24 unit/content/receiver/geometry/editing checks pass. [Content evidence](c-learning-content.md). |
| Modelica | pymoca 0.9.3 parses both generated programs and verifies one/two unique controller instances and bindings. [Reference](system-modelica-reference.log), [branched](system-modelica-branched.log). External Buildings execution is not claimed. |

The [local manifest](release-local.json) records the final inputs, module hash,
counts and proof files. Hosted acceptance remains pending. Earlier spike artifacts
and initial failed gates remain historical, with corrected passing gates linked above.

Receiver 1.2.0 passed actual anonymous browser delivery and an identical-session
retry with readable, matching acknowledgements (`duplicate:false`, then `true`).
Exactly one synthetic verification record was submitted. Current-sheet-only
access is preserved. [Live receiver evidence](receiver-live-delivery.json).
The supplied Workspace endpoint is stored as repository secret
`QUIZ_RESULTS_ENDPOINT`, and `QUIZ_RESULTS_MODE=remote` is configured. The hosted
portal and its origin still require verification after deployment; browser suites
intercept receiver POSTs to avoid adding test records.

The supported physical component list, explicit flow/thermal conditions and
semantic profile are described in the [runtime contract](../contracts/runtime-api.md),
[semantic profile](../contracts/semantic-validation.md), and packaged model-basis
page. These tests do not establish universal standards certification or calibrated
building performance.
