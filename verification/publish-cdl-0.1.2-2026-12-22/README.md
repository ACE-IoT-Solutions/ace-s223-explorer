# Published CDL 0.1.2 and worker protocol 9 — December 22, 2026

Published source: `05d44a5a2127f29494a234016880756ed6371d16` on `deploy`.
Its full tree equals merged `main` commit
`2b671cc1107a3076f0ecd09ea56ee682809efe6f`. PR #3 supplies worker-owned
immutable dataset lifetime and RDF boundary improvements; PR #5 pins the two
shared diagram packages to the published 0.1.2 crossing fix. Inspector stays 0.1.0.
The upstream package release identifies clean source
`8c4484c6022325868b9bcc9fbeff9524220fab16`.

All ten core CI jobs (51186964346) and all nine Pages jobs (51187510767) pass,
including generated conformance, independent constraints, published control
benchmarks and the scoped physical/reference checks. Native tests pass 611 cases
with nine explicitly ignored manual checks. Core production browser acceptance
passes 60 cases and skips one development-only receiver fixture. Pages development
passes 61; Pages production passes 60 and skips that fixture. See
[actual jobs, inputs and artifact identities](ci-workflows.json).

All 30 selected hosted HTML, JavaScript, CSS, WASM and validation-JSON files match
the actual successful Pages artifact byte for byte. The native browser module is
`598fb54729d4cb651d70685008172bd9782f61296fd20fac8c7e942a5989b456`;
it also exactly matches the module exercised by the captured complete CI runtime
comparisons. The inspector module remains separately identified in the asset
receipt. Archive ZIP, downloaded tar and contained file hashes identify different
containers and are recorded separately.

[Retained runtime](ci-retained-runtime.json) checks complete retained/stateless
results, native physical/series payloads, progress and lifetime failures. Its
[exact RDF input](ci-retained-input.trig) and [request](ci-retained-request.json)
are retained. [Current full artifacts](ci-current-runtime-artifacts.json) compare
all 15 shipped models; [inference equivalence](ci-reference-equivalence.json)
retains the five-model source/validator/binary identities. These runtime and
semantic checks do not replace independent physical references or certify
arbitrary building models. Domain job artifacts retain their own case scope.

The 0.1.2 local visual capture separately checks 24 actual screenshot pixels in
both themes, including overlapping branches and nearby differently typed
crossings. Against 0.1.1, the same executable detects 12 failures. That dated
capture is preserved in [local package acceptance](../shared-cdl-0.1.2-2026-12-22/README.md); it does not
certify the exact user screenshot location or every possible CDL graph.

[Receiver health](receiver-health.json) is a read-only check of the configured
published receiver. Version 1.2.0 reports bound-workbook storage. No participant
records or result submissions are requested; browser submissions are mocked.
Live workbook result delivery is not established. Apps Script source and its
current-sheet-only manifest are unchanged from the preceding release.

Fresh hosted Chromium acceptance passes **60 cases**, skips the one development-only
receiver fixture, and reports zero failures or flaky cases. The complete report,
generated captures and exact hash are retained. All result submissions are mocked.

The portal's Validation page retains original physical capture dates, binary
identities, limits and blocked cases. Human acceptance, remaining workspace lint
cleanup and the few-seconds interactive target stay open. The prior local
whole-build comparison showed no material speed improvement; this release does
not claim a new hosted performance or whole-building accuracy result.
