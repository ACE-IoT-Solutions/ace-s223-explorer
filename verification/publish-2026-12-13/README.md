# Publication verification — 2026-12-13

This release migrates CDL/CXF inspection, layout, routing and Vue rendering to
the published ACE packages. S223 authoring and graph-derived physical graphics
remain native Rust/WASM features. Package versions and local gate results are in
[local-verification.json](local-verification.json).

Independent RDF validators and OpenModelica validated all 15 current examples,
including 13 control exports. The [selected corpus](generated-conformance-final/result.json)
contains the actual inputs, generated artifacts and complete external reports.
Fresh native and WASM artifacts match that corpus; keyed context records are
compared as multisets while opaque values, other arrays and numeric RDF lexical
forms retain their exact meaning and ordering.

The [current simulation receipt](closed-loop-native-current/result.json) executes
16 scenarios across two physical AHUs with unchanged controllers and exact
reviewed fault/mode expectations. [Actual WASM replay](closed-loop-wasm/result.json)
compares every result, observation series and APAR outcome. Declared undetected
faults, educational model bounds and outstanding human paper review remain
explicit; these checks do not establish field calibration or universal coverage.

[Local logs](local-checks/) distinguish development, production remote-mode and
isolated mocked retry checks. No browser acceptance run submits real quiz rows.
The workbook-bound receiver and current-sheet-only OAuth scope remain unchanged.

The [current independent physical reference](independent-physics-current/result.json)
executes all eight reviewed design cases with the published Buildings equal-percentage
valve function. Full traces, compiler logs, convergence results and deliberately
broken coil/leakage controls are retained. The bundled historical evidence stays
byte-identical; [current economizer parity](economizer-simulation/result.json) is a
separate receipt.

Fresh [creation drafts](authoring-current/result.json) and
[composite drafts](composite-current/result.json) retain all official Info/Warning
findings and match the native reports exactly; no structural Violations are
allowed. These are distinct from the zero-findings completed-model gate.
[Contextual sensors](contextual-current/result.json) cover all 19 recipes/18 classes
with zero findings and a rejected duplicate-observer control.

Published and verified on December 14: [publication manifest](publication.json),
[all-green CI receipts](ci-workflows.json), [hosted acceptance](hosted-browser.log)
and [hosted asset hashes](hosted-assets.json). The [release record](../release.md)
identifies the exact deployed source and current verification scope.

Current [physical replay](current-physical-apar/report.json) contains sixteen
reviewed unchanged-controller scenarios plus the two actual thermal-instability
cases. [External source-graph validation](current-physical-oracles/result.json)
checks all eighteen archived scenarios and rejects a malformed Fan. All 28
detector outcomes are retained in each trace; per-rule physical coverage is a
separate bounded claim. Model, authoring and physical CI groups run independently.
The cold benchmark runs in a fresh Node process immediately after the WASM build,
as in the core workflow; native Rust checks remain required afterward.

The portable [MAT-based physical capture](mat-physics-current/result.json) and
[unit execution](mat-units/result.json) retain actual independent compiler values
when CSV omits parameter aliases. SciPy decodes the MAT container; the adapter
resolves signed dataInfo references and expands only verified constant parameter
blocks onto the actual simulation time axis. Missing outputs and varying
parameter blocks fail; no native expected values fill missing columns.

The independent physical harness disables algebraic tearing so its linear
electrical flow analogue remains intact at exactly zero valve conductance.
OpenModelica 1.27's default tearing failed that case with a singular DASSL
iteration matrix; adding artificial leakage would change the reference physics.
The supported setting is documented in the
[compiler flags](https://openmodelica.org/doc/OpenModelicaUsersGuide/v1.27.1/omchelptext.html#tearingmethod).
The adapter requires a successful integration message as well as a result file:
a partial MAT left by a failed solve is rejected before decoding.

[Bulk-memory measurements](bulk-memory-performance.json) compare three cold,
fresh-process reference compiles per browser binary. LLVM bulk-memory instructions
reduce the measured local range from 833–857 ms to 664–727 ms, with the same full
semantic checks. The two-second CI limit remains unchanged. Browser requirements
are recorded in the runtime contract; hosted verification follows deployment.

Fresh-cache development acceptance exposed a late Vite dependency-discovery
reload that closed the newly opened CDL viewer. The shared diagram, Vue viewer
and inspector packages are now prepared up front. Both viewer flows pass from
a new development cache and assert exactly one document load. The browser-test
budgets also honor their existing two-minute readiness waits. Quiz consent tests
use keyboard activation of the actual checkbox, avoiding the privacy-policy
link embedded in its label. These changes preserve the production bundle's
bytes; the comparison is recorded in `prebundle-production-parity.json`.
