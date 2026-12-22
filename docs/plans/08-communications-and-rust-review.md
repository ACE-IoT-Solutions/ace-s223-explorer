# Communications, educational outcomes, and Rust performance review & workplan

Review date: 2026-12-21. This review evaluates the repository across two axes:

1. **Clarity of communications and educational outcomes** across lessons, labs, glossary, workspace UI, diagnostics, and validation reporting.
2. **Idiomatic and performant utilization of Rust** across the 13 workspace crates (`crates/*`), including the WASM boundary and hot paths in RDF, SHACL, graphics, Brick projection, and plant simulation.

Every finding below is grounded in direct inspection of the codebase and `cargo clippy --workspace --all-targets -- -W clippy::pedantic`.

---

## Summary

- **Educational architecture is strong, with a small tail of stale copy and workspace friction.** Following the [2026-12-20 pedagogy pass](07-pedagogy-review.md), the core curriculum, `OneSensorTrace.vue`, `LessonLayerDemo.vue`, and core labs align on `guideline36-two-zone` and `urn:pid:guideline36-two-zone:entity:supply-temp`. Remaining gaps are stale references to the older `apar-instrumented-ahu` model and repository process in a few files, raw machine enum badges in Analytics, raw N-Triples IRIs in SHACL report views, inconsistent Workspace terminology, and dense validation prose.
- **Rust crate structure and lint hygiene are strong, while hot-path allocations and redundant roundtrips limit interactive speed.** `#![deny(missing_docs)]` is enforced across library crates and `cargo clippy --workspace --all-targets -- -W clippy::pedantic` yields only 1 warning in authored crates (`crates/s223-rdf/src/application.rs`). However, uncached reconstruction of the 10,449-line equipment catalog, repeated full-graph Turtle/TriG serialization-and-reparse roundtrips, triple-evaluated scene queries, and `serde_json::Value` roundtrips directly explain the browser medians recorded on `ValidationPage.vue` (~7.35 s to HMI, ~10.20 s for a semantic rename to reach HMI, ~20.86 s to completed simulation).

---

## Part 1 — Clarity of communications & educational outcomes

### Verified strengths to preserve

- **Curriculum spine:** Modeling fundamentals (Lessons 1–5) build cleanly into the five model consumers (Lessons 6–10), with misconceptions explicitly targeted, worked answers collapsed under `Show answer`, and three takeaways at the end of each lesson (`web/src/data/lessons-v2.json`, `web/src/components/LessonSectionContent.vue`).
- **Cross-layer identity & change salience:** `OneSensorTrace.vue`, `LineagePanel.vue`, and `LayerChangeTracker` (`web/src/lib/layer-change-tracker.ts`) carry a single Property IRI across tabs and surface persistent affected-layer summaries after edits.
- **Honest "Reads / You add" and validation scope:** `LayerHeader.vue` and `LayerReadsAdds.vue` distinguish model-backed defaults from user-entered values, and `ValidationPage.vue` clearly separates completion, applicability, conformance, native/WASM parity, and independent physical benchmarks.

### Findings

1. **Stale model and process wording in learner-facing text**
   - `web/src/components/LessonInferenceDemo.vue` (line 18) still tells the learner *"Use the same instrumented AHU as the other lessons"* and *"pinned model inference engine"* while fetching `models/one-model-running.ttl` (`guideline36-two-zone`).
   - `web/src/data/lessons-v2.json` (`lesson-8-rule-patterns`) still states *"Analytics reads the instrumented AHU’s air path, equipment and ten required signal Properties"*, and 9 source `basis` entries across `lesson-2`, `lesson-3`, `lesson-5`, and `lesson-9` retain *"at the public commit"*.
   - `web/src/data/labs-layers.ts` (the source file imported by `scripts/generate-layer-learning.ts` to generate `web/src/data/labs-v2.json`) still refers to *"running instrumented AHU"* and *"authored cooling PI"* for exercises whose links open `guideline36-two-zone` (where Guideline 36 blocks are generated and must be detached before editing).

2. **Raw machine tokens and unframed stacked panels in Workspace layers**
   - `web/src/components/workspace/GuidelineAhuAnalytics.vue` (line 20) renders raw camelCase enum values in badges (`{{row.applicability}}` → `notApplicable`, `{{row.state}}` → `healthy`/`fault`), whereas `web/src/components/generated/FddView.vue` (line 37) formats human labels (`Not applicable`, `Evidence needed`).
   - `web/src/components/WorkspacePage.vue` (line 40) stacks three analytics panels (`GuidelineAhuAnalytics`, `GuidelineAnalytics`, `FddView`) without a brief header explaining how Guideline 36 AHU conditions, terminal alarm outputs, and NIST APAR rules differ and relate.
   - `web/src/components/SemanticReportView.vue` (line 39) displays raw N-Triples IRIs (`<code>{{ issue.focus }}</code>`, `Path: <code>{{ issue.path }}</code>`) without clickable focus actions (`selectSource` / `focusTarget`) or human-readable labels via `sourceLabel`. Fallback messages in `crates/s223-wasm/src/semantic_messages.rs` (lines 17–28) are generic (`"Add the required value for ..."`, `"Select Focus to inspect..."`).

3. **Terminology drift across Workspace panes**
   - The Workspace mixes terms for the same three concepts across `LayerHeader.vue`, `GenerationStages.vue`, `LayerTour.vue`, and `EditorPage.vue`: *"model-backed settings"*, *"supplied context records"*, *"implementation records"*, *"operating inputs"*, *"semantic"*, and *"model"*.

4. **Simulation preset fallback mismatch**
   - `web/src/components/generated/SimulationView.vue` (line 17) falls back to `examples/simulation-request.json` (`single-duct-vav`), and `web/src/lib/project.ts` (line 95) resets `simulationPreset` to `referenceRequest` whenever a project ID changes before `loadNamedExample` overrides it for mapped examples.

5. **Validation page scannability**
   - `web/src/components/ValidationPage.vue` mixes domain verification boundaries with raw engineering metrics (`7.35 s` / `20.86 s` / `10.20 s` medians, SHA-256 module hashes, VDI 6007 / BOPTEST / BESTEST details) in dense paragraphs.

### Workplan — Communications & educational outcomes (C19 / B30)

- [x] **C19.1 — Remove remaining stale model/process prose**
  - Update `web/src/components/LessonInferenceDemo.vue`, `web/src/data/lessons-v2.json` (`lesson-8-rule-patterns` and the 9 source `basis` entries), and `web/src/data/labs-layers.ts` so all generator inputs and components describe the shared two-zone model (`guideline36-two-zone`) and editions without git-commit or legacy-example drift.
  - Re-run `scripts/generate-layer-learning.ts` and `npm run quiz:review:check --prefix web` to confirm zero drift.
- [x] **B30.1 — Humanize Analytics badges and frame the three Analytics sections**
  - Map `applicability` and `state` in `web/src/components/workspace/GuidelineAhuAnalytics.vue` to human-readable labels matching `FddView.vue`.
  - Add a concise introductory guide at the top of the Analytics tab in `web/src/components/WorkspacePage.vue` distinguishing Guideline 36 AHU fault conditions, Guideline 36 terminal alarms, and NIST APAR rules.
- [x] **B30.2 — Make SHACL findings navigable and readable**
  - In `web/src/components/SemanticReportView.vue`, display `sourceLabel` alongside the raw IRI and add a `Focus` button wired to `selectSource` / `focusTarget` when the focus node exists in the model.
  - Expand `crates/s223-wasm/src/semantic_messages.rs` with plain-language repair hints for common S223 constraints (`hasMedium`, `hasObservationLocation`, `ConnectionPoint` direction, `hasProperty`).
- [x] **B30.3 — Unify Workspace vocabulary and default simulation fallback**
  - Standardize on **Model facts**, **Layer settings**, and **Simulation assumptions** across `LayerHeader.vue`, `GenerationStages.vue`, `LayerTour.vue`, and `EditorPage.vue`.
  - Align `SimulationView.vue`'s fallback request and `project.ts`'s default reset with `guideline36-two-zone-plant-request.json` when no example-specific request is supplied.
- [x] **B30.4 — Improve `ValidationPage.vue` scannability**
  - Add a compact **"Verified vs. not yet validated" summary table** near the top of `web/src/components/ValidationPage.vue` and tuck binary hashes and raw benchmark capture numbers into `<details>` blocks while keeping all accuracy bounds and limitations intact.

**Acceptance:**
- Zero occurrences of `"instrumented AHU"` in core running-model lessons/demos/generator inputs, zero `"public commit"` provenance leaks in learner text, and zero raw camelCase enum badges in Analytics.
- Browser acceptance tests pass for Learn, Workspace Analytics, RDF Semantic Report focus, and Validation page rendering (dev and production base path).

---

## Part 2 — Idiomatic & performant utilization of Rust

### Verified strengths to preserve

- **Clean crate modularization & documentation discipline:** 13 focused crates with `#![deny(missing_docs)]` and clean `clippy::pedantic` status (1 wildcard-import warning in `crates/s223-rdf/src/application.rs`).
- **Pre-encoded official ontology & cached QUDT/control metadata:** `crates/s223-shacl/src/official_source.rs` decodes `S223G002` binary triples into `OnceLock`, and `crates/s223-model/src/{qudt,functions}.rs` use `OnceLock` with indexed lookups.

### Findings — Performance bottlenecks

1. **`s223_model::equipment_catalog()` allocates a 10,449-line `Vec<EquipmentTemplate>` on every call**
   - `crates/s223-model/src/catalog.rs` (line 5) builds thousands of heap `String` and `Vec` allocations from scratch on every call.
   - Called ~27 times across non-test code (`pid-model/src/{compiler,validation}.rs`, `s223-graphics/src/lib.rs`, `s223-plant-sim/src/topology/network.rs`, `s223-cdl/src/lib.rs`, etc.), including inside per-equipment loops.
   - Similarly, `brick-view/src/projection.rs` re-parses `ontology/brick/projection-classes.json` with `serde_json::from_str` on every `generate()` call (lines 21–24) and calls `pid_model::brick_authoring::catalog()` inside a per-subject loop (line 143).

2. **Full-graph Turtle/TriG serialization-and-reparse roundtrips and `to_string()` sorting**
   - `crates/s223-rdf/src/lib.rs` (lines 42–49, 146–163): `DatasetStore::iter()` clones the entire dataset into a `Vec` on every iteration; `Graph::serialize()` runs `quads.sort_by_key(|quad| quad.to_string())`, allocating a `String` per quad solely for sorting.
   - `crates/s223-shacl/src/lib.rs` (lines 118–180): `Engine::validate_infer()` serializes the graph to `asserted_turtle` and re-parses it via `shifty_parse::load_turtle` (instead of building `oxrdf::Graph` directly from default-graph quads), formats `inferred_turtle`, concatenates `format!("{asserted_turtle}{inferred_turtle}")`, creates a second `Graph` to parse `model_turtle` again, and iterates all quads again just to compute `applicable`.
   - `crates/s223-wasm/src/prepared_model.rs` (lines 22–139): `pure()` clones all quads and allocates `quad.subject.to_string()` inside a `loop`; `exact_key()` calls `q.to_string()` on every quad, sorts `Vec<String>`, and joins them into one large `String` on every cache lookup—including cache hits.

3. **Triple RDF evaluation in `s223-graphics`, SPARQL scanning in `brick-view`, and redundant work in `s223-wasm`**
   - `crates/s223-graphics/src/layout_pipeline.rs` (lines 21–36): Loops `for variant in [1, 0, 2]` and runs `generate_scene(graph, &document, true)` up to 3 times—repeating `graph.application_union()`, `equipment_catalog()`, and multiple SPARQL queries (including the multi-join `edge_query`) each time, even though only `document.equipment[i].layout` coordinates change between variants. `crates/s223-graphics/src/lib.rs` (lines 49–53) then roundtrips `Scene` through `serde_json::Value` just for `restore_json`.
   - `crates/brick-view/src/source.rs` (lines 68–72): `Model::read()` copies the graph via `application_union()` and runs a `SELECT ?s ?p ?o` SPARQL query instead of iterating `graph.store()` directly.
   - `crates/s223-wasm/src/workspace_api.rs` (lines 172–202): `workspace_manifests` evaluates `"all"` (including SVG generation and CDL/Modelica exports), converts `output.{scene,brick,fdd,cdl}` and `projection.document` to `serde_json::Value` + `.to_string()` solely to compute `DefaultHasher` fingerprints, re-runs `graph_api::prepare(dataset)` and `pid_model::project_graph` a second time, and discards the rendered artifacts.
   - `crates/s223-wasm/src/lib.rs` (lines 68–72): `validate_project` runs full `compile_project` (including `to_trig`, `to_turtle`, and full `SemanticReport`), then re-parses the resulting JSON string into `serde_json::Value` just to extract `diagnostics`.

4. **Per-timestep string-keyed map allocations in `s223-plant-sim`**
   - `crates/s223-plant-sim/src/network_runtime.rs` (lines 90–130) allocates `BTreeMap<String, _>`s and clones `StepAssumptions` + `inputs` on every timestep (`0..=count`).

### Findings — Idiomatic Rust improvements

1. **Non-test `.unwrap()` / `.expect()` / `RefCell::borrow_mut()` density**
   - Static scan across non-test `.rs` files: `pid-model` (234 `unwrap`, 98 `expect`), `s223-wasm` (102 `unwrap`, 23 `expect`), `s223-graphics` (61 `unwrap`), `s223-g36` (32 `unwrap`), `s223-rdf` (29 `unwrap`, 2 `panic!`), `s223-plant-sim` (26 `unwrap`).
   - Boundary unwraps such as `row.get("mappedA").unwrap()` in `crates/s223-graphics/src/lib.rs` (line 178) or panicking `RefCell::borrow_mut()` in `crates/s223-rdf/src/lib.rs` (line 37) can abort the WASM worker if violated.

2. **Stringly-typed RDF comparisons & `serde_json::Value` structural roundtrips**
   - Tight loops frequently call `quad.subject.to_string()`, `quad.object.to_string()`, or `format!("{ns}predicate")` (`s223-shacl/src/lib.rs`, `s223-wasm/src/layer_resources.rs`, `s223-graphics/src/binding_metadata.rs`) instead of matching `TermRef::NamedNode(n)` against `const` IRIs.
   - `pid-model/src/editor/state.rs` (lines 65–95) and `s223-wasm/src/layer_stages.rs` (lines 84–86) serialize typed Rust structs to `serde_json::Value` to inspect/compare fields or restore IRIs rather than using typed visitors / `PartialEq`.
   - Internal unordered maps default to `BTreeMap<String, _>` rather than `HashMap` / `FxHashMap` (already present in `Cargo.lock` via `rustc-hash` / `foldhash`).

3. **WASM boundary & test layout**
   - Every WASM call re-passes and re-parses full TriG datasets across JS↔WASM (`web/src/lib/wasm.ts`).
   - Integration-style `*_tests.rs` files live inside `src/` across `s223-wasm`, `s223-graphics`, and `brick-view`; `crates/s223-rdf/src/application.rs` has 1 `clippy::pedantic` wildcard-import warning.

### Workplan — Rust performance & idioms (A36 / A37)

- [x] **A36.1 — Cache static catalogs and JSON mappings in `OnceLock`**
  - Cache `equipment_catalog()` in `crates/s223-model/src/catalog.rs` (returning `&'static [EquipmentTemplate]` or `OnceLock`-backed lookups `equipment_template(id)` / `equipment_by_class(class)`), and cache `brick-view`'s `projection-classes.json` and `brick_authoring::catalog()` lookups.
- [x] **A36.2 — Remove RDF serialize/reparse roundtrips and string-sorted cache keys**
  - In `crates/s223-rdf/src/lib.rs`, add non-allocating `visit_quads` / borrowed iteration and sort serialized quads by structured term comparison instead of `quad.to_string()`.
  - In `crates/s223-shacl/src/lib.rs`, populate `oxrdf::Graph` directly from `Dataset` default-graph quads and compute `applicable` directly from the `shifty` session/inferred triples without re-parsing `asserted_turtle` or `model_turtle`.
  - In `crates/s223-wasm/src/prepared_model.rs` and `static_layers.rs`, replace `exact_key`'s full-graph `String` join with a 128-bit / SHA-256 structural hash over borrowed quad terms and eliminate `.to_string()` allocations inside `pure()`'s fixpoint loop.
- [x] **A36.3 — Query once per layout & replace `Model::read` SPARQL scan**
  - Refactor `crates/s223-graphics/src/layout_pipeline.rs` so RDF topology, groups, and edges are queried once and shared across layout variants `[1, 0, 2]`. Replace `Scene` → `serde_json::Value` → `Scene` in `s223-graphics/src/lib.rs` with a typed `RestoreIds` pass.
  - Replace `Model::read` in `crates/brick-view/src/source.rs` with direct iteration over `graph.store()`.
- [x] **A36.4 — Streamline `workspace_manifests`, `validate_project`, and `s223-plant-sim` inner loop**
  - Avoid computing/discarding SVG + CXF/Modelica strings and re-running `prepare()` inside `workspace_manifests` (`crates/s223-wasm/src/workspace_api.rs`), and avoid parsing `compile_project` output in `validate_project` (`crates/s223-wasm/src/lib.rs`).
  - Pre-index simulation nodes and properties as dense `usize` IDs in `crates/s223-plant-sim/src/network_runtime/prepare.rs` so the timestep loop operates on flat `Vec<f64>` slices instead of cloning `BTreeMap<String, _>`.
- [x] **A36.5 — Stateful WASM dataset handle (stretch / protocol v2)**
  - Retain parsed/compiled graph snapshots in a WASM-side registry keyed by handle/revision so `generate_workspace_layer`, `workspace_manifests`, `inspect_guideline36`, and `simulate_from_graph` do not re-transfer and re-parse full TriG strings across JS↔WASM.
- [ ] **A37.1 — Boundary error-handling, idiomatic RDF term matching, and clippy cleanliness**
  - Replace wildcard import in `crates/s223-rdf/src/application.rs`, eliminate boundary `.unwrap()` / panicking `RefCell` borrows in `s223-rdf`, `s223-graphics`, and `s223-wasm`, and replace hot-loop `quad.*.to_string()` / `format!` checks with `TermRef` / `NamedNodeRef` comparisons.

**Acceptance:**
- `RUSTUP_TOOLCHAIN=1.85.0 scripts/check-rust.sh` and `cargo clippy --workspace --all-targets -- -W clippy::pedantic` pass with 0 authored-crate warnings.
- Native/WASM artifact parity (`node scripts/check-wasm.mjs`, `node scripts/check-published-models.mjs`, `node scripts/check-branched-wasm.mjs`), `python3 scripts/check-reference-equivalence.py`, and Playwright dev/production suites remain green.
- Re-measure browser timing medians (HMI load, semantic rename to HMI, and simulation completion), capture a new receipt in `verification/`, and package `web/public/validation/browser-medians.json` via `scripts/package-validation-status.py` and `ValidationPage.vue` per root `AGENTS.md`.


## Implementation notes — December 21 follow-up

The completed items above describe the implemented scope, not certification of
all graphs or complete closure of the acceptance checklist. See the
[dated local evidence](../../verification/communications-rust-review-2026-12-21/README.md)
and plan 07's appended follow-up.

- A36.3 shares successful operation-local query results across layout candidates;
  geometry and routing still execute for each candidate. A typed restoration pass
  is compared against the prior JSON traversal on three nested graph fixtures.
- A36.4 prepares dense node/edge/coil indexes and reuses passive thermal-step
  buffers. Reporting, property and control boundaries still use ID maps. Summaries
  still validate controls and compute the HMI scene; they skip discarded export
  strings and repeated graph preparation.
- At this December 21 checkpoint, A36.5 was deferred. That build still transfers
  TriG. The December 22 continuation below implements the registry lifecycle and
  worker protocol change.
- A37.1 is partial: fallible RDF borrows, missing physical endpoints, typed
  membership/comparisons and an explicit application import are implemented.
  Global non-test panic removal and zero authored pedantic warnings are not
  claimed. The review's estimate of one warning was inaccurate for the executed
  all-targets command. Consolidating generated duplicate class-depth match arms
  removes the dominant warning source without suppressing unrelated lints.
- Static catalog APIs now return borrowed cached slices. Consumers clone only when
  they need an owned editable template; no permissions or ontology scope changes
  are introduced.
- Fresh current artifact parity replaces historical full-artifact replay in CI
  because additive manifest fields and supplied defaults intentionally change the
  artifact schema. The historical checker/captures are preserved unchanged.
  Fresh independent conformance and physical/control gates remain separate and
  required; runtime agreement does not replace them.
- Human novice/practitioner acceptance remains pending. Local browser checks and
  performance captures do not establish human learning outcomes, hosted release
  verification or new independent physical accuracy.

### Executed checkpoint

- Native Rust: 606 passed, 0 failed, 9 explicitly ignored manual checks. Frontend:
  73 passed. Actual native/WASM artifacts match for all 15 shipped v1 examples;
  all three established WASM checks and the five-model semantic comparison pass.
- Paired local browser medians (three fresh contexts per engine, same frontend):
  HMI 8.10 → 6.67 s; completed simulation 22.70 → 19.05 s; semantic rename to HMI
  10.98 → 9.09 s. These are respectively 18%, 16% and 17% faster in this local
  capture, not a few-seconds performance pass or hosted result. Raw worker/DOM
  jobs, hashes, host load and capture timestamps are retained.
- The all-targets pedantic command exits successfully but reports 1,303 unique
  source-location/code/message warnings: 8 in the generated catalog and 1,295
  handwritten locations (including tests). The full categorized audit is retained
  in `clippy-audit.json`; A37.1 remains open. This is materially different from the
  original review's one-warning estimate.
- Browser matrix results are recorded in the dated review receipt. Human learning,
  fresh independent physical execution and hosted release verification remain
  distinct from these software checks.

### Remaining A37 cleanup order

1. Audit public input boundaries and replace reachable panics with diagnostics;
   distinguish checked static data and prepared solver invariants from unchecked
   user input. Keep invalid-input and recovery behavior in the regression suite.
2. Address numeric cast/comparison findings with explicit bounds and preserved
   solver/reference tolerances; avoid mechanical numerical rewrites.
3. Add API error/panic documentation and return-value annotations; remove wildcard
   imports in small reviewed groups. Split long functions along existing domain
   boundaries, with complete artifact/physical trace comparisons retained.
4. Re-run the same all-targets command, retain a unique-location audit and only
   close A37.1 when the authored warning count actually reaches zero.

Generated warning consolidation is not evidence that handwritten crates are
pedantic-clean. The current audit is a concrete baseline for this remaining work.

CI now captures the all-targets pedantic JSON stream and a categorized audit as
`rust-quality-audit`. The parser reproduces the local 1,303-location capture and
rejects incomplete/empty streams. This makes the remaining backlog visible;
configuring this job neither closes A37 nor establishes a successful remote run.

The complete development and production-base-path browser matrices each pass 59
cases, skip the one unconfigured receiver fixture case, and report zero failures
or flaky cases. See `review.json` for actual report hashes and capture timestamps.

## Continuation — December 22, 2026

Worker protocol 9 adds explicit worker-session dataset registration, four retained
operation dispatches and release. Browser transport reuses a handle for
`generate_workspace_layer`, `workspace_manifests`, `inspect_guideline36` and
`simulate_from_graph`. Each worker owns at most three live snapshots; LRU release
occurs between completed calls. Cancellation fences queued work and late replies,
and a restarted worker obtains a new session. Stateless APIs remain available.
Failed RDF preparation retains its diagnostic outcome rather than changing the
consumer's error shape. Other stateless operations still accept source text.

Native checks cover complete retained/stateless values, parse-cache eviction,
immutable copies, capacity, explicit release, stale/foreign handles, malformed
calls, contention and ID exhaustion. Actual WASM checks retain all four complete
outputs, simulation progress and complete current native physical/series parity.
The focused six-case browser run passes; complete development/production
acceptance and new whole-build performance medians are recorded separately in
`verification/rust-quality-followup-2026-12-22/` as they execute.

The full native suite passes 611 tests with nine manual checks ignored; frontend
checks pass 80 tests. The RDF crate passes all-targets Clippy with ordinary and
pedantic warnings denied, without new suppressions. Its fallible snapshot/cache
access and typed subject matching replace remaining borrowed-state panics and
hot-loop formatting. Simulation diagnostic extraction and restoration now return
failure envelopes instead of panicking on an empty diagnostic list or JSON
restoration failure.

Machine-applicable cleanup, explicit test imports and documented RDF API errors
reduce the captured handwritten warning count from 1,295 to 1,119; four generated
catalog warnings remain. A37.1 and the few-seconds interactive target remain open.
No human learning or new independent physical accuracy is inferred from runtime
parity. Publication of the preceding protocol-8 build has its own Linux run and
hosted checks, separate from this implementation.


Protocol-9 continuation acceptance passes 60 development and 60 production-base-path
browser cases, with the configured-receiver fixture skipped in each. Actual
retained/stateless outputs, native physical/series parity and all 15 complete
artifact comparisons pass. Whole production-build medians remain effectively
unchanged: HMI 6.14 → 6.11 s, simulation 17.71 → 17.64 s and rename 8.71 → 8.59 s.
This does not close the few-seconds target. The new lifecycle/transport behavior
is verified for the four listed operations; other stateless APIs still take text.
