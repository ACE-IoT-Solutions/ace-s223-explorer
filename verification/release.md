# Educational preview release — December 22, 2026

Published and verified: [ACE S223 Explorer](https://ace-iot-solutions.github.io/ace-s223-explorer/).
Deployed source: `88d68fa0f70ed5ab0672b99446e4a20ae87d4111` on `deploy`
(worker protocol 8). Its full source tree equals the reviewed main merge
`3ea25138bdae3995fa4a3d535e6f793a47240caf`.

This preview brings the model-first workspace, additive thermal inputs, explicit
validation limits, source-backed designer-input counts, persistent layer-change
badges and native generation improvements into the public build. Human learning
acceptance and the few-seconds interactive performance target remain open.

| Verification | Result and evidence |
| --- | --- |
| CI | All ten core and nine Pages jobs pass, including generated conformance, independent constraints, published control benchmarks and physical/reference execution. [Receipts](publish-2026-12-22/ci-workflows.json). |
| Native | The Pages build executes 606 passing tests, with nine manual checks explicitly ignored. [Evidence index](publish-2026-12-22/README.md). |
| Browsers | Pages development: 60 pass. Production and core: 59 pass, one development-only receiver fixture skipped. Fresh hosted acceptance: 59 pass, one skip, no failures or flaky cases. [Complete hosted report](publish-2026-12-22/hosted-browser.json). |
| Hosted assets | All 26 selected HTML, JavaScript, CSS, WASM and validation-receipt files match the actual successful Pages artifact byte for byte. [Hashes](publish-2026-12-22/hosted-assets.json). |
| Quiz receiver | Read-only health reports receiver 1.2.0 and bound-workbook storage. Current-sheet-only access is preserved. Browser result submissions are mocked; live workbook delivery is not established by these checks. [Health](publish-2026-12-22/receiver-health.json). |

[Publication manifest](publish-2026-12-22/publication.json) binds these checks to
the deployed source, input locks, binaries and tool versions. Earlier failed
attempts are retained. Inspector deadlines now match neighboring native operations;
benchmark evidence uses fresh run/attempt paths outside restored Rust caches.
Exact assertions, no-overwrite guards and numerical criteria remain enabled.

The portal's final **Validation** page keeps the dates, binary identities,
physical detection limits and case scope of its original captures. Passing
runtime checks do not certify arbitrary building physics or human comprehension.
The protocol-9 worker-dataset/RDF continuation in
[PR #3](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/pull/3) is separate
from this published build. Its local timing comparison shows no material further
speed improvement; remaining workspace lint work also stays open.

[Previous release record](release-2026-12-14.md) preserves the December 14
deployment and its original evidence without changing its claims or dates.
