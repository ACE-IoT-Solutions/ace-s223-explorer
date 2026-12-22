# Shared CDL 0.1.2 and worker protocol 9 — December 22, 2026

Published and verified: [ACE S223 Explorer](https://ace-iot-solutions.github.io/ace-s223-explorer/).
Deployed source: `05d44a5a2127f29494a234016880756ed6371d16` on `deploy`.
Its full tree matches merged `main` commit
`2b671cc1107a3076f0ecd09ea56ee682809efe6f`. Subsequent evidence-only changes
preserve the deployed application source.

Both shared CDL diagram packages use published **0.1.2**, carrying the upstream
crossing-mask fix. The inspector remains 0.1.0. The release also includes the
worker-owned dataset lifecycle and RDF boundary improvements from PR #3.
No local copy of the CDL router is introduced.

| Verification | Result and evidence |
| --- | --- |
| CI | All ten core and nine Pages jobs pass, including reference/control execution, generated conformance and independent constraints. [Actual jobs and artifacts](publish-cdl-0.1.2-2026-12-22/ci-workflows.json). |
| Native | 611 tests pass; nine manual checks remain explicitly ignored. [Evidence index](publish-cdl-0.1.2-2026-12-22/README.md). |
| Browsers | Pages development: 61 pass. Pages/core production: 60 pass and one development-only receiver fixture skipped. Fresh hosted acceptance: 60 pass, one skip, no failures or flaky cases. [Complete hosted report](publish-cdl-0.1.2-2026-12-22/hosted-browser.json). |
| Runtime | All 15 current full artifact comparisons pass. Retained/stateless values, native physical/series payloads and lifetime failures pass on the exact WASM module served by Pages. [Runtime receipt](publish-cdl-0.1.2-2026-12-22/ci-retained-runtime.json). Runtime agreement remains separate from independent physical accuracy. |
| Hosted assets | Two comparisons confirm that all 30 selected HTML, JS, CSS, WASM and validation-JSON files match the successful Pages artifact byte for byte. [Final hashes](publish-cdl-0.1.2-2026-12-22/hosted-assets.json). |
| Quiz receiver | Read-only health reports 1.2.0 and bound-workbook storage. Browser submissions are mocked; live result delivery is not established. Current-sheet-only source/manifest are unchanged. [Health](publish-cdl-0.1.2-2026-12-22/receiver-health.json). |

The local crossing regression checks pass 24 screenshot-pixel samples in both
themes; the same executable detects 12 failures on 0.1.1.
[Package acceptance](shared-cdl-0.1.2-2026-12-22/README.md) records the selected
fixtures and limits. This does not certify every CDL graph or reproduce the exact
location of the user's screenshot.

[Publication manifest](publish-cdl-0.1.2-2026-12-22/publication.json) retains actual
source, lock, artifact, binary, tool, date and report identities. The published
native WASM SHA-256 is
`598fb54729d4cb651d70685008172bd9782f61296fd20fac8c7e942a5989b456`.
The selected physical captures on Validation keep their original dates and
binary identities. Human learning, remaining workspace lint cleanup and the
few-seconds speed target stay open. No new hosted performance or whole-building
accuracy acceptance is inferred.

[Previous protocol-8 release](release-2026-12-22-protocol8.md) preserves the earlier
December 22 publication record byte for byte.
