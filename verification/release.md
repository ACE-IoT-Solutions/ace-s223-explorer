# Release acceptance — 2026-12-02

Local acceptance is complete. GitHub Actions and hosted Pages verification are
pending; a workflow file alone is not deployment evidence. This record will be
updated with the actual release commit, CI run and live checks after publication.

| Gate | Current evidence |
| --- | --- |
| Rust 1.85 | 104 tests, formatting, dependency direction, generated TypeScript drift and the WASM target pass. [Native log](parameter-rust.log). |
| Actual WASM | Native parity passes for the reference and every branched property/node/edge/controller sample; volume mutations change equations. [Reference](release-wasm-runtime.json), [branched](a9-wasm-parity.json). |
| Size and startup | 3,410,898 gzip bytes. Production Chromium worker reference compilation: 1,072 ms cold, 313 ms warm, complete and conformant with zero findings. [Browser measurement](release-browser-runtime.json). |
| Independent semantics | Complete 141,904-triple source closure isomorphic with Jena; asserted graphs match for the reference/branched examples, and exact inferred graphs plus actionable findings match for both examples and three published models. [Comparison log](release-reference-equivalence.log). |
| Browser flows | 25 development and 24 production checks pass, including all six lab regressions, keyboard/mobile/a11y, persistence, RDF exchange, generation, simulation and quiz. Production skips the development-only mocked remote receiver. [Development](release-browser-dev.log), [production](release-browser-production.log). |
| Learning | 10 lessons, 61 terms, 5 labs, 93 reviewed questions, bank release 3; 15 unit/content/receiver checks pass. [Content evidence](c-learning-content.md), [unit log](release-web-unit.log). |
| Modelica | pymoca 0.9.3 parses both generated programs and verifies one/two unique controller instances and bindings. [Syntax log](release-modelica.log). External Buildings execution is not claimed. |

The [local manifest](release-local.json) records exact inputs, module hash and
individual comparison files. Earlier spike artifacts and the initial keyboard
failure remain explicitly historical. That scroll-region issue was corrected
before the final green browser suites.

Quiz results remain in browser storage. Receiver 1.1.0 has mocked validation,
fixed-workbook, web-context and deduplication checks; no live Google Sheet is
configured or claimed. Pages enables optional collection only with an explicit
`QUIZ_RESULTS_MODE=remote` repository variable and endpoint configuration.

The supported physical component list, explicit flow/thermal conditions and
semantic profile are described in the [runtime contract](../contracts/runtime-api.md),
[semantic profile](../contracts/semantic-validation.md), and packaged model-basis
page. These tests do not establish universal standards certification or calibrated
building performance.
