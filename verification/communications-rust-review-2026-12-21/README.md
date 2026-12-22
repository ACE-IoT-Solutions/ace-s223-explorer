# Communications, pedagogy follow-up and Rust performance

This bundle captures local implementation checks for plans 07 and 08. Historical
physical, learning and published-release receipts remain unchanged. Directory date
identifies the review; individual receipts record execution timestamps, including
UTC execution on December 22.

## Implementation scope

Native layer manifests now distinguish required designer inputs from supplied
settings, software implementation records and coverage findings. The shared
running example has one missing Analytics threshold, zero other required new
inputs and seven explained aggregate Brick feed warnings. Its simulation receives
the explicit supplied two-zone boundary assumptions. Lessons use those same native
counts and identify the remaining exercises.

Analytics explains its three families of checks and uses readable badges. Actual
SHACL findings retain raw identities while providing deterministic source labels,
repair hints and a focus action. A preserved RDF source is validated directly.
Workspace vocabulary distinguishes model facts, layer settings and simulation
assumptions; Validation separates its scope summary from detailed measurements.

Rust caches static catalogs; shares immutable RDF snapshots; hashes structured
terms; sorts borrowed terms; avoids SHACL serialize/reparse and Scene JSON
roundtrips; memoizes topology queries across layout candidates; and reads Brick
triples directly. Summary generation omits discarded SVG/CXF/Modelica exports and
repeated preparation. Validation returns diagnostics directly. Passive thermal
substeps use prepared dense indexes and reused buffers while reporting/control
boundaries retain typed ID maps.

## Evidence boundaries

- Native/WASM comparisons test shared runtime behavior, not independent physical
  accuracy. Complete current artifact parity is checked separately from unchanged
  historical independent captures. Fresh independent semantic checks retain their
  own scope and inputs.
- `browser-probe.mjs` uses the established worker/DOM timing method with fresh
  Chromium contexts. Paired engine runs use the same frontend, host and sole app
  preview at port 4191. Raw runs retain module identity, host load, jobs and errors.
- Browser acceptance checks software behavior, including two committed edits
  within 1.5 seconds and readable/focusable findings from actual native validation.
  It cannot establish novice comprehension or independent practitioner success.
- Human sessions remain pending under the linked
  [protocol](../pedagogy-review-2026-12-20/human-acceptance-pending.md).
- The stateful WASM registry is deferred protocol work. Complete pedantic lint
  cleanliness is not claimed. The review's original single-warning estimate did
  not match the executed all-targets audit; generated duplicate match arms were
  consolidated without broadly suppressing authored warnings.
- Hosted release verification and new independent physics execution are not
  established by this bundle. Existing physical captures retain their dates and
  identified binaries.

The release pipeline compares complete freshly generated native/WASM artifacts
using `scripts/check-current-runtime-artifacts.mjs`. The original historical replay
checker remains available unchanged; its older full artifact schema does not
certify additive manifest fields or intentionally changed defaults. Independent
conformance, OBC and building-physics jobs remain separate release requirements.

## Measured checkpoint

Rust reports 606 passing tests, no failures and nine explicitly ignored manual
checks. Frontend tests report 73 passes. Complete current native/WASM artifacts
match for 15 shipped examples; the five-model semantic comparison and three
established WASM checks pass. Individual command logs and captured inputs are
retained here.

Three-run local medians changed from 8.10 to 6.67 seconds for HMI load, 22.70 to
19.05 seconds for completed simulation, and 10.98 to 9.09 seconds for a semantic
rename to reach the HMI. The few-seconds target remains open. This paired run is
sequential rather than randomized; raw host-load observations and worker/module
identities accompany the measurements.

`clippy-audit.json` records 1,303 unique primary-location/code/message warnings
from the executed all-targets pedantic command: eight in the generated catalog
and 1,295 handwritten locations, including tests. The command exits successfully,
but the zero-authored-warning acceptance criterion is **not met**. The major
categories are wildcard imports, long functions, missing API error documentation,
return-value annotations and numeric casts/comparisons. This backlog warrants a
separate measured cleanup rather than a broad lint suppression or an unreviewed
numerical rewrite in the performance pass.

The running model's complete physical result, observation series, diagnostics,
injected faults and conformance flag also equal the December 20 captured payload
exactly, using the same source project and simulation request. The
`simulation-baseline-equality.json` receipt excludes only the intentionally
changed manifest and semantic metadata, records those exclusions, and identifies
both native binaries and inputs. This is regression evidence against our prior
implementation, not a fresh independent physical reference.

An initial development matrix was interrupted at a stale exact-copy assertion in
the observation-repair check. Its expectation was updated from “model prerequisites
to complete” to the new “model or projection requirements to review” wording; the
actual repair and Property-preservation assertions remain intact. Only the complete
rerun is eligible for passing acceptance. Two early focused-selector failures were
also corrected before the new three-case communications check passed.

Ordered maps remain where their ordering is observable in artifacts or ledgers.
The optimization uses dense indexes in the numerical inner loop and typed sets
for membership, rather than replacing every ordered collection mechanically.

`scripts/audit-rust-quality.py` reproduces every captured warning location from
the actual Cargo JSON stream. Empty, truncated and finish-only streams are
rejected. CI is configured to upload this audit and its raw input on subsequent
runs; that configured job alone is not evidence of remote execution or lint
cleanliness.

## Browser acceptance

The complete development and production-base-path matrices each report **59
passed, one skipped, zero failed and zero flaky**. The skipped acknowledgement /
retry case requires a configured receiver endpoint fixture, which this single
local preview does not provide. These runs do not verify a live workbook. The
three new communications scenarios also pass in their dedicated run.

Final selected-receipt publication is checked separately at `/` and
`/ace-s223-explorer/`. Those post-packaging reports are retained in this directory;
they verify the final navigation position, receipt bytes/hashes, working evidence
links, themes, narrow-screen accessibility and unavailable-evidence behavior.
