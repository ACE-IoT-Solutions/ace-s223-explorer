# Generation and readiness performance follow-up — December 14, 2026

This change fixes premature completion reporting and removes repeated native manifest work. It does **not** meet the few-seconds interactive generation target. The current preview is http://127.0.0.1:4191/; this follow-up has not been published.

## Measured behavior

The full two-zone model contains 948 Functions and 43 equipment entities. `examples/guideline36-two-zone.json` and the frozen sixth-pass profiling input have the same SHA-256, `35fdc885e60bc60429b13ab112c2d2a1b15de2cf6d2817edaf3da7710ada3507`.

| Work | Before | After | Interpretation |
| --- | ---: | ---: | --- |
| Native full baseline-comparison finishing | 9.22 s | 3.79 s | 59% lower; normalized complete output unchanged |
| Native current manifests | 554 ms | 302 ms | Shared snapshot indexing and observation repair preparation |
| Browser first HMI | 7.24 s | 7.35 s | No meaningful improvement |
| Browser completed physical simulation | 20.74 s | 20.86 s | No meaningful improvement |
| Browser first good DOM reading | 21.40 s | 21.09 s | Separate from simulation completion |
| Semantic rename to HMI | 10.14 s | 10.20 s | No meaningful improvement |
| Semantic rename to completed simulation | 22.09 s | 22.53 s | Target remains open |

Browser figures are medians of three fresh Chromium runs at 1440×900 against the same local preview address. A real inspector rename changes `vav-1` to `PerfVAV`; this is not a geometry-only edit. Worker jobs, runtime identities, DOM milestones, statuses, page errors and host load are retained in `before-*.json` and `after-*.json`. These are local measurements, not hosted latency guarantees or a statistically established regression. No heavy validation jobs ran during the timing series.

The native profiles are isolated single runs with the same frozen input and toolchain, rather than repeated medians. `s223-stages-before.log` and `s223-stages-after.log` retain the phases. The retained after profile predates only the independent simulation-packaging change, which does not execute in artifact generation.

## Implementation

- Build labels, model subjects and the project-root fallback once per snapshot, and share that index while normalizing evaluated manifests. Preserve label ordering, named graph behavior, blank nodes and target normalization.
- Prepare observation repairs once for each distinct missing Property across evaluated layers. Preserve pending consumers and existing recipes when no new recipe is available. Avoid projecting the graph when no missing resources need repairs.
- Serialize an identity-mapped physical simulation envelope directly. Imported resource mappings still use the original source-IRI restoration path. A 961-sample, 27,775,532-byte full-model trace measured 85 ms for legacy packaging and 20 ms for direct packaging natively. This is a packaging measurement, not a fourfold simulation speedup.
- Await shared operating-context work and report the actual physical simulation, analytics, control inspection and operator-render stages. Keep previous graphics visible while reporting updates. Completion waits for the current operator render to reach the DOM; resetting simulation cannot leave a completed status behind. Deferred layers are described explicitly rather than called ready.

The current full and pure-S223 baseline snapshots have different semantics and retain separate manifest evaluations. Existing requested-layer generation continues to defer unused consumers. This change does not claim to remove every repeated manifest build or reduce the complete-export contract.

An exact-request routing cache was tested and **removed**: rename HMI generation was 3.75 s before versus 3.85 s with the candidate, and WASM linear-memory high-water rose from 668,139,520 to 670,629,888 bytes. Single-run figures cannot establish a speed difference; they provide no reason to retain the extra cache. `node-before.json`, `node-after.json`, `candidate-output-parity.json` and `artifact-replay-cache-candidate.json` are explicitly candidate evidence, not final-build evidence. No new routing cache remains in the implementation.

## Verification

The full native gate passed 582 tests; all 69 frontend tests and the typecheck/build passed. Browser acceptance passed 44 tests with one expected isolated-receiver fixture skip. [Validation and final source/binary identities](validation.json), [native gate](s223-perf-rust-final.log), [browser acceptance](s223-perf-browser-acceptance.log), [artifact parity](artifact-replay-final.json), and [16-case numerical replay](closed-loop-result.json) are retained alongside this review. A separate [full 961-sample graph-simulation comparison](graph-simulation-parity.json) matches the complete normalized before/after envelope, including semantic metadata; both compressed raw envelopes are retained. Its sequential two-module process is a correctness probe, not an isolated performance benchmark. Artifact replay compares complete fresh outputs to the previously independently validated corpus, including RDF terms modulo blank-node identity. It does not claim another execution of the external validators. The closed-loop replay compares all 16 actual WASM physical results, bound observation series and APAR outcomes to the pinned real-controller native receipts, preserving documented detection limits.

`workspace-readiness.spec.ts` holds actual native worker replies for simulation, operator rendering and control inspection. It checks pending status before release, final status afterward, simulation reset, and one inspection per exact dataset. It does not substitute fake simulation results.

No equations, timesteps, sample counts, semantic-validation requirements, or Google Sheets scopes were weakened. Existing current-sheet-only receiver access remains unchanged.

## Remaining performance work

Initial HMI and semantic rename still spend seconds in compilation and graph-derived layout; the full physical run still dominates time to completed readings. The native baseline-comparison improvement is outside the initial requested-layer path and therefore does not improve those browser timings. B29 and A34 stay open for the interactive speed target. Further work needs separately measured compilation, layout and physical-run improvements, while retaining full artifact and numerical parity.

## Reproduction

From the repository root with the canonical preview already running:

```sh
node verification/performance-generation-2026-12-14/browser-probe.mjs rerun-1
npx --prefix web playwright test --config web/playwright.publish-check.config.ts web/tests/browser/workspace-readiness.spec.ts --workers=1
```

The browser probe writes a named receipt next to itself. Use a new name to preserve captured measurements. Native manual profiles are ignored tests in `generation_profile_tests.rs`, enabled with explicit `S223_PROFILE_DOCUMENT`, `S223_PROFILE_OUTPUT`, and `S223_PROFILE_STAGES=1`; simulation packaging additionally requires `S223_PROFILE_REQUEST=examples/guideline36-two-zone-plant-request.json`. The rejected-cache Node probe remains available to explain the experiment, but its candidate binary is not a required shipped artifact.
