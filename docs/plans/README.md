# ACE S223 Explorer implementation roadmap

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
