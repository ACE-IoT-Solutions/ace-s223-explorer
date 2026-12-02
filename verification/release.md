# Release acceptance — 2026-12-02

The semantic, numerical and learning baseline is verified. Cloud startup
optimization and the reported canvas drag/grid corrections are in progress.
Hosted verification remains pending; a workflow file alone is not deployment
evidence. This record will include the final release commit, CI run and live checks.

| Gate | Current evidence |
| --- | --- |
| Rust 1.85 | 105 tests, formatting, dependency direction, generated TypeScript drift and the WASM target pass. [Candidate native log](cold-candidate-rust.log). |
| Actual WASM | Native parity passes for the reference and every branched property/node/edge/controller sample; volume mutations change equations. [Reference](release-wasm-runtime.json), [branched](a9-wasm-parity.json). |
| Size and startup | Optimized candidate: 3,214,099 gzip bytes; Node 22 cold 1,411 ms / warm 324 ms. Full source/work/timer preserved. [Candidate evidence](cold-performance.md). Earlier Chromium baseline: [measurement](release-browser-runtime.json). Fresh Linux and final browser checks remain required. |
| Independent semantics | Complete 141,904-triple source closure isomorphic with Jena; asserted graphs match for the reference/branched examples, and exact inferred graphs plus actionable findings match for both examples and three published models. [Comparison log](release-reference-equivalence.log). |
| Browser flows | The prior baseline passed 25 development and 24 production checks, including all six lab regressions, keyboard/mobile/a11y, persistence, RDF exchange, generation, simulation and quiz. New drag/grid regressions are being added. Production skips the development-only mocked remote receiver. [Development](release-browser-dev.log), [production](release-browser-production.log). |
| Learning | 10 lessons, 61 terms, 5 labs, 93 reviewed questions, bank release 3; 15 unit/content/receiver checks pass. [Content evidence](c-learning-content.md), [unit log](release-web-unit.log). |
| Modelica | pymoca 0.9.3 parses both generated programs and verifies one/two unique controller instances and bindings. [Syntax log](release-modelica.log). External Buildings execution is not claimed. |

The [local manifest](release-local.json) records exact inputs, module hash and
individual comparison files. Earlier spike artifacts and the initial keyboard
failure remain explicitly historical. That scroll-region issue was corrected
before the final green browser suites.

Quiz results remain in browser storage. Receiver 1.2.0 has mocked validation,
current-sheet-only, missing-binding and deduplication checks; the supplied endpoint is stored as a repository secret, but anonymous health
checks currently return Google HTML. Live collection is not yet verified. Pages enables optional collection only with an explicit
`QUIZ_RESULTS_MODE=remote` repository variable and endpoint configuration.

The supported physical component list, explicit flow/thermal conditions and
semantic profile are described in the [runtime contract](../contracts/runtime-api.md),
[semantic profile](../contracts/semantic-validation.md), and packaged model-basis
page. These tests do not establish universal standards certification or calibrated
building performance.
