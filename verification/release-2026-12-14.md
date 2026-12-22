# Shared CDL viewer release — 2026-12-14

Published and verified: [ACE S223 Explorer](https://ace-iot-solutions.github.io/ace-s223-explorer/).
Deployed source: `757255a5d669ef724318638c5c057bd00b65b064` on `deploy`.
Both the [Pages release](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/actions/runs/49217710315)
and [core workflow](https://github.com/ACE-IoT-Solutions/ace-s223-explorer/actions/runs/49217711781)
passed every job. Subsequent evidence-only commits preserve that deployed source.

Exported CXF and generated control source use the published shared CDL diagram,
Vue viewer and inspector packages, including routing, selection, camera controls
and composite navigation. The local inspector preserves model Property and
Function provenance. Physical S223 editing and model-derived engineering views
remain in Rust/WASM. Bulk-memory instructions reduce buffer-copy work, and eager
development dependency preparation prevents the first diagram from reloading
the page. Browser acceptance asserts that each viewer retains one document load.

| Verification | Result and evidence |
| --- | --- |
| CI | All 15 jobs across the release and core workflows pass. [Receipts](publish-2026-12-13/ci-workflows.json). |
| Native and frontend | 579 Rust, 69 frontend and 24 Python oracle-tool checks pass. [Local evidence](publish-2026-12-13/README.md). |
| Browsers | 43 CI development, 42 CI production and 42 hosted checks pass; production/hosted skip one development-only fixture. Fresh-cache local acceptance passes all 43. [Hosted log](publish-2026-12-13/hosted-browser.log), [fresh-cache log](publish-2026-12-13/local-checks/full-cold-development-browser.log). |
| Semantic and generated artifacts | 15 current examples independently validated; 13 Modelica controls translated; complete fresh native/WASM artifacts match the captured independent inputs. Draft recipes cover 76 creation, 9 composite and 19 contextual-sensor cases. [Evidence index](publish-2026-12-13/README.md). |
| Physical and control execution | 16 full native/WASM closed-loop scenarios match. Eight independent balance cases and actual scalar/vector unit execution pass on OpenModelica 1.27.1; both external constraint engines validate the 18-scenario graph archive. [CI physical results](publish-2026-12-13/ci-physical-results.json). |
| Reference performance | Core cold/warm: 1,850/343 ms. Pages cold/warm: 1,853/371 ms. Both pass the unchanged 2,000 ms limits; gzip WASM is 6,609,416 bytes. [Core](publish-2026-12-13/ci-core-runtime.json), [Pages](publish-2026-12-13/ci-pages-runtime.json). |
| Hosted assets | HTML and both native/shared-inspector WASM assets match the actual successful Pages artifact byte-for-byte. [Hashes](publish-2026-12-13/hosted-assets.json). |
| Quiz receiver | Remote collection remains configured through the repository secret. Receiver health reports version 1.2.0 and bound-workbook storage; current-sheet-only OAuth scope is preserved. Browser submissions are mocked in release acceptance. [Health](publish-2026-12-13/receiver-health.json). |

[Publication manifest](publish-2026-12-13/publication.json) binds these results to
the deployed source and retains earlier candidate failures. Reference compilation
timings vary with runner hardware; the measured gates retain their original
limits and are separate from whole-page loading time.

Simulation and APAR coverage follow the [runtime](../contracts/runtime-api.md)
and [APAR](../contracts/apar.md) contracts. The [previous release record](release-2026-12-03.md)
preserves the December 3 deployment and its historical timing failures.
