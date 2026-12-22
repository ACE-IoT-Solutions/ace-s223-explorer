# ACE S223 Explorer implementation roadmap

Current local app: **http://127.0.0.1:4191/**. Historical preview ports mentioned in earlier checkpoints have been retired; their saved evidence remains on disk. Port 4184 serves rendered review documents.

The implementation scope comes from [the recovered source plan](source-plan.md).
The active user instruction requests implementation of all three workstreams and
a verifiable learning portal. The source plan's documentation-only deliverable
describes the earlier planning task; it does not limit this implementation task.
The supplied workspace is `ace-s223-explorer`; the source calls the product
`ace-s223-primer`. This checkout is the implementation destination.

## Workstreams and execution

| Coordinator | Packages | Scope |
| --- | --- | --- |
| A: Rust | A0–A11 | RDF, SHACL, typed model, project compiler, Brick, graphics, FDD, CDL, Modelica, simulation, WASM, CLI |
| B: Web | B0–B9 | Vue portal, interactive P&ID editor, diagnostics, generated views, worker, exports, accessibility, deployment |
| C: Learning | C0–C6 | Curriculum, sources, ten lessons, glossary, guided labs, quiz bank and receiver, content QA |

Each workstream has a coordinator that delegates verified tasks to parallel
lower-cost workers. There are four agent slots including the root, so coordinators
are staggered to leave two slots for implementation workers. Coordinators must
record actual evidence and outstanding requirements; a stub or a passing narrow
test does not complete a work package.

## Architecture and contracts

The editor project is the source of truth. Rust compiles it into an S223 RDF graph;
validation and inference run over that graph. Brick is a derived presentation
layer. Editor function blocks compile to the verified official `s223:Function`
class with application implementation/binding metadata. The pinned ontology has
no `s223:FunctionBlock` class. All domain logic
lives in Rust crates built for native and WASM targets; the web app consumes a
JSON boundary, without duplicating the domain implementation in TypeScript.

Contracts to establish and verify before consumers implement them:

- `pid-project-v1`: versioned JSON schema, frozen reference fixture and migrations.
- WASM: explicit JSON input/output operations and generated TypeScript types.
- Diagnostics: `code`, `severity`, `message`, `targets[]`; targets focus editor objects.
- Generated artifacts: scene, bound FDD rules, CDL/CXF and Modelica export formats.
- Reference example: single-duct VAV AHU with mixing box, filter, chilled-water coil
  and valve, supply fan and sensors; chilled-water loop, VAV box and zone.
- Stable glossary term identifiers shared by lessons, editor help and quizzes.

The producer coordinator must document file paths, schemas and consumers before
claiming that these contracts are ready.

## Milestone acceptance

| Gate | Required joint demonstration |
| --- | --- |
| M0 | Native/WASM foundations; pinned official ontology and Brick version; official-shapes inference spike compared with a reference validator; shell/canvas spike; curriculum and source policy |
| M1 | Place and connect equipment; pan/zoom, undo, autosave; compile and export Turtle; lessons 1–3 |
| M2 | Official SHACL validation/inference, Turtle import, diagnostics focus, Brick containers/toggle and inspector; lessons 4–6 and core glossary |
| M3 | Generated graphic with routed lines and point bindings; topology-bound FDD and evaluation; lessons 7–8 and first 30 quiz items |
| M4 | Function-block wiring; CDL/CXF/Modelica exports; topology-derived physical simulation closed with CDL execution in worker; trends; lessons 9–10 and guided labs |
| M5 | Native/WASM/browser gates, size/performance budget, CLI, accessibility, agent-facing files, Pages deployment, 60+ reviewed quiz items and consent-gated receiver |

## Completion evidence required

- Every package in every workstream has measurable acceptance and direct evidence.
- Rust native tests and wasm32 builds pass; domain dependencies respect boundaries.
- Official ontology artifacts are pinned with provenance and license information.
- SHACL Core, SPARQL constraints and required inference are verified against an
  independent reference, including published examples. Limited support is disclosed
  and remains incomplete where the source requires more.
- Reference project compiles, validates and produces meaningful graphics/FDD/CDL;
  generators are verified against graph changes, not only a fixed example.
- Physics conserves the supported mass/energy relationships and reports unsupported
  equipment/topologies through diagnostics instead of fabricated output.
- Browser tests exercise the complete learning and authoring flows, persistence,
  imports/exports, diagnostics focus, worker simulation, and accessibility.
- Lessons and 60+ quiz questions use original prose and checked source references;
  quiz review drift checks and receiver behavior pass.
- Deployment evidence proves the requested Pages portal is reachable and usable.

## Risks and unresolved choices

SHACL-AF/SPARQL in WASM is the first feasibility gate. Downstream SHACL-dependent
work must wait for an explicit spike verdict. Full conformance cannot be inferred
from a small hand-picked validator. Ontology facts require primary-source checking.
Clause-level citations require a licensed standard and must not be invented.
The app must report unsupported physics clearly. Bundle size and startup need
measured budgets. Product/repository publication identity and the external quiz
receiver deployment require authoritative configuration before external writes.

All workstreams and the requested hosted portal are verified within the declared
semantic and physical scope. [Release evidence](../../verification/release-live.json)
records the source commit, full CI run, live browser checks and receiver retry.

## Follow-up: standards and vision review (2026-12-03)

The closing statement above reflects the acceptance tests each workstream wrote for
itself. A later review judged the product against the source plan's vision and the
pinned standards files directly. It found the RDF/SHACL/compile foundation sound,
and these parts of the vision undelivered or thin:

| Vision element | State at review | Follow-up |
| --- | --- | --- |
| Brick classes as containers | Not delivered; containers are S223 only and `brickContainers` is unused | A17, B11 |
| Brick as presentation abstraction | Overlay and list; no Points, no equipment-level `feeds` | A17, B11 |
| CDL controls components via function block references | One hardcoded PI; CXF, Modelica and executed controller differ | A15, B12 |
| FDD from the graph | One fixed-threshold rule | A16 |
| Artifacts generated from compiled S223 | CDL, FDD and simulation driven by editor JSON | A14 |
| P&ID editor | Labelled cards, form-driven wiring | B13 |
| S223 correctness | Vocabulary real; boundary points, roles and setpoints misapplied or app-private | A12 |
| S223 breadth | 9 of 112 equipment classes, 1 of 17 sensor classes | A13 |
| All logic in Rust | Containment and layout rules duplicated in TypeScript | B15 |
| Learning content | Teaches the tool more than the standard | C7–C10 |

Follow-up packages are appended to each workstream plan: A12–A19, B10–B16, C7–C10.

| Gate | Required joint demonstration |
| --- | --- |
| M6 | S223 corrections (A12), graph-only generator entry points (A14), editor corrections (B10), domain rules out of TypeScript (B15), content corrections (C7) |
| M7 | Block library with user-wired multi-block sequences and conformant CDL/CXF (A15, B12); FDD rule library (A16); Brick Points, equipment-level feeds and Brick-class containers (A17, B11); regulating reference loop (A18) |
| M8 | Catalog breadth with P&ID symbols (A13, B13, B14); independent conformance evidence (A19); S223-centred curriculum, rebalanced quiz and new labs (C8–C10); portal parity (B16) |

Evidence rule for these gates: a claim about a standard is accepted only with the
pinned standard file or an independent tool as the witness. Tests authored with the
code show regression safety, not conformance.

Owner decisions (2026-12-03):

- open223.info is the accepted source for S223; no byte-comparison with the ASHRAE
  endpoint and no licensed text are required.
- The Standard 231 version used by ace-cdl-explorer (the pinned `cdl-*` crates and
  their bundled CXF core) is the CDL authority.
- Guideline 36 was deferred here; reopened 2026-12-12 (see "Guideline 36 reopened" below). Nothing in M6–M8 depends on it.

Implementation evidence:

- The [per-requirement ledger](../../verification/followups/requirements.json)
  and [completion audit](../../verification/followups/final-evidence-audit.md)
  distinguish verified implementation from separate package and human acceptance.
- Brick-class container authoring is implemented as specified. The actual
  [blank-canvas reference acceptance](../../verification/followups/b11-blank-reference/project.json)
  and independent exported-Brick receipts retain its exact checkpoint.

Owner update (2026-12-03): upstream CDL changes were handled by the owner in
that repository. The owner subsequently confirmed publication; the four pinned
`cdl-*` crates are now0.2.0. The [publication receipt](../../verification/followups/cdl-published-release.json)
and [current external replay](../../verification/followups/final-external-replay.md)
record dependency identity, actual CXF validation and Buildings/Modelica
translation. Local work remains downstream; no competing upstream implementation
or publication is authorized by this plan.

### Second review pass (2026-12-03, about 15:00)

A second independent pass over the uncommitted working tree found the S223
corrections (A12) fully delivered and most of the engine for A13–A17 real: 17 of 17
sensor classes, 74 named equipment classes, Brick Points that validate against the
pinned Brick shapes, standard `Reals.PID` in CXF, and a CDL graph regenerable from
RDF. It also found defects the new work introduced and a UI that does not yet use
the new engine. New packages: A20–A22, B17–B18, C11–C12. A20, B17 and C11 join M6.

The `cdl-blocks` open decision is closed: the pinned crates are 0.2.0 and execute
every bundled core class.

### Third review pass (2026-12-04)

Every follow-up package was ticked; five independent audits tested the claims.
Confirmed: A12 and A20 hold, no invented terms in 113 emitted graphs, 75 of 75
recipe graphs conform under TopBraid, Brick exports validate, CDL regenerates
byte-identically from RDF on 10 of 12 examples, OpenModelica translates all 11
emitted files, the Rust inspector and Brick palette are live, and domain logic is
out of TypeScript. Not met: Turtle import to a diagram, UI control authoring end to
end, usable APAR, closed-loop economizer and fan sequences, reachable setpoints, an
operator display, and lesson depth. New packages: A23–A25, B19–B20, C13.

The Brick-container decision is still open. As coded, a container is one S223
entity matching one of nine fixed recipes, with only the Brick class label stored.


Owner decision (2026-12-04, third-pass response): Brick containers are flexible
presentation containers that can wrap selected S223 content, with class-specific
presets offered as optional starting points. This replaces the nine-recipe-only
restriction. Physical containment, logical System membership and measurement
locations remain explicit S223 relationships; a presentation grouping must not
invent those relationships or assert arbitrary class equivalence.

### Fourth review pass (2026-12-07)

Most third-pass packages hold. Confirmed: schema validates every example, no
silent actuator no-ops, every simulated example settles, CXF and Modelica are
identical from project and RDF and translate in OpenModelica, APAR works from the
UI with first-class fault injection, control authoring reaches generated CDL from
blank, and lesson depth doubled. Not met: editing imported RDF without corrupting
it, simulating a from-blank model, an operator display with equipment, Brick
containers that export real Brick relations, and hunting on a realistic coil
(masked by moved setpoints). New packages: A26–A29, B21–B22, C14.

Brick containers now have two forms: nine presets that create S223 contents, and a
free wrap of any pinned Brick class around any selection, stored only in the
application graph. The wrap answers the open decision as "user-specified", but its
export is not yet usable Brick.


Fourth-pass implementation follow-up: **47 of 48 findings verified**, with only the human APAR paper comparison in A28.8 outstanding. The fan fault is implemented. Publication is confirmed as ANSI/ASHRAE Standard 223-2026, with Lesson 1 updated. Flexible Brick containers now emit standard relations, enforce class compatibility, preserve source selections and offer 15 populated optional presets. See the [rendered fourth-pass review](../../verification/fourth-pass/review.html) and its exact evidence ledger; earlier descriptions above preserve the state observed by reviewers.

### Fifth review pass (2026-12-11)

Reviewed against the core point: one model drives simulation, control, HMI and
analytics with a little added context each. True in the engine, not shown in the
UX or the content. New packages: A30 (manifest, lineage, shared keys, coverage,
partial-layer isolation and context-only re-evaluation), B23–B26 (one workspace,
cross-highlighting, change badges, first run, worker consolidation, local quiz
ergonomics and glossary previews), C15 (curriculum spine, baseline contrast,
in-lesson WASM demos and lesson-ID migration safety).

### Guideline 36 reopened (2026-12-12)

Owner direction: generate control from the equipment for configurations Guideline
36 specifies, so the control layer needs only designer-provided values as added
context. This supersedes the 2026-12-03 decision to defer Guideline 36. New
packages: A31, B27, C16. First slice: VAV reheat terminal plus the multi-zone AHU
supply-air temperature and static pressure resets. Source decided 2026-12-12: the
Buildings library's open CDL implementations of Guideline 36; pin a release and
build an import path to the pinned CDL crates.

Fifth-pass implementation follow-up: **all 63 requirements verified within their stated scopes**, including reopened A31/B27/C16. The [rendered fifth-pass review](../../verification/fifth-pass/review.html) links every original requirement to evidence. Final checks include 511 native tests, 56 frontend unit tests, production-WASM four-hour/native comparison, and scoped browser workflows for topology, coverage, recovery, generated source, learning labs and the fault tour. Earlier review paragraphs retain the reviewers’ original snapshots; earlier requested human paper approval remains separately tracked.

### Sixth review pass (2026-12-12)

Checked every fifth-pass and Guideline 36 tick by running the code. The
structures all exist and the core mechanics hold (lineage, layer isolation,
import from Buildings, reference comparisons, topology-based recognition, the
two-zone closed loop). What is overstated: coverage and reads/adds counts are
not true of the model; generated control needs placeholder inputs and authored
AHU loops; the default example takes about a minute to load; ten older labs
describe a UI that no longer exists. Follow-ups: A32, A33 (`01-rust-crates.md`),
B28 (`02-web-app.md`), C17 (`03-learning-content.md`).

Follow-up implementation checkpoint: **47 of 50 items checked within scope** in A32/A33/B28/C17. The [rendered follow-up review](../../verification/sixth-pass/review.html) and [machine-readable receipt](../../verification/sixth-pass/acceptance.json) retain the original findings and scoped evidence. Validation includes 567 native tests, 59 frontend tests, 13 distinct workspace browser scenarios, five learning browser scenarios, and actual native/WASM artifact and physical-trace parity. The default model appears in 0.613 s; its HMI takes 12.595 s, so the few-second target remains open. The later upstream CDL release and human Addendum p comparison also remain open. Earlier fifth-pass receipts are preserved; these changes have not been deployed.

### Seventh review pass (2026-12-12, later)

Checked the sixth-pass ticks by running the code. Real progress: the full AHU
controller is imported and matches OpenModelica, placeholders are gone,
suspension is scoped, the workspace opens in half a second and its edit, repair
and Undo loop works. Three things stand between the tool and its point: the
generated economizer runs backwards (same wiring in the pinned and upstream
Buildings source; cause to be established); the reads/adds counts still do not
count what the user added; and the lessons use a different model from the app.
Follow-ups: A34, A35, B29, C18.

Solo performance follow-up: [review and evidence](../../verification/performance-review/review.md), with a [rendered bundle](../../verification/performance-review/review.html). Report-local SPARQL declaration reuse and idle simulation-worker retention are implemented and validated (569 native tests, 60 frontend tests, 18 browser scenarios; actual native/WASM parity). The first-HMI target remains open. The performance candidate is served separately on localhost:4190; the previous review build and receipts remain available.


Performance continuation checkpoint: native geometry equivalence and demand-driven workspace consumers are implemented. Layout edits and history retain valid physics; requested views keep other consumers explicitly pending; deletion checks full layer uses before confirmation. Validation passes 575 native tests, 63 frontend tests, 13 workspace and five lesson browser cases, plus actual native/WASM artifact/full-trace, incremental/full and RDF lexical/dataset parity. [Rendered evidence](../../verification/performance-followup/review.html), [review source](../../verification/performance-followup/review.md). The separate candidate is localhost:4191. The first-HMI target and seventh-pass follow-ups remain open; earlier review receipts and previews are preserved.

## Published benchmark checkpoint — December 14, 2026

[Published benchmark validation](05-published-benchmark-validation.md) records four locally passing OBC/G36 control families, independent Modelica comparisons and the remaining BOPTEST/physical-model scope. The new CI gate is configured but has not yet run on Linux. This checkpoint does not close whole-building or field-validation requirements.

## Building-physics checkpoint — December 14, 2026

[Executed room-air validation](../../verification/building-validation-2026-12-14/review.html) checks sensible storage and ventilation against independent Buildings volumes. The [new standalone thermal network](06-building-thermal-networks.md) adds wall mass, surface exchange and scheduled gains, with selected 60-day VDI room-envelope comparisons. The earlier air/water API remains blocked for those envelope assumptions; selected two-way coupling and interzone checks now pass with illustrative parameters; automatic construction-data conversion and whole-building validation remain open. See the [benchmark plan](05-published-benchmark-validation.md).

## Pedagogy checkpoint — December 20, 2026

The [pedagogy review and implementation pass](07-pedagogy-review.md) records the
shared two-zone learning model, cross-layer change summaries, revised exercises
and quiz, and navigation/workspace improvements. Its
[local evidence](../../verification/pedagogy-review-2026-12-20/README.md) separates
automated functional acceptance from outstanding human learning and practitioner
reviews. It does not close whole performance or physical-validation packages.
The single current app preview is `http://127.0.0.1:4191/`; older port references
above describe historical checkpoints, not additional active app builds.

## Communications and Rust follow-up — December 21, 2026

[Review and implementation scope](08-communications-and-rust-review.md) follows the
original pedagogy review with native designer-input counts, current-model exercises,
readable findings, and RDF/graphics/simulation allocation reductions. New evidence is
kept separately in
[`verification/communications-rust-review-2026-12-21/`](../../verification/communications-rust-review-2026-12-21/).
Human learning sessions, complete pedantic lint cleanup and the stateful WASM
protocol remain distinct outstanding work; historical physical captures retain
their original dates and binary identities.
