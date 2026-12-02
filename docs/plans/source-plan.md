# Plan: phased workplans for the ACE S223 Primer

## Context

`ace-s223-primer` is an empty directory (not yet a git repo). The goal is a new learning portal for
ASHRAE Standard 223, in the same family as `../bacnet-network-calculator`, `../ace-cdl-explorer` and
`../ace-hmi-primer`. Its centrepiece is a P&ID visual editor that composes S223 concepts inside Brick
class containers; the compiled S223 model then generates graphics, FDD rules and a CDL program.
All logic lives in Rust crates that build for WASM.

**This task's deliverable is documentation only**: phased workplans in `docs/` that three teams can
execute. No code, scaffolding or `git init` is part of this task.

### Decisions already made (from your answers)

| Topic | Decision |
| --- | --- |
| Teams | 3 workstreams: **A** Rust crates (incl. generators + sim), **B** Web app (editor + portal shell), **C** Learning content |
| S223 fidelity | Full RDF graph + SHACL validation/inference running in WASM, loading the official ontology |
| Live values | New composable plant-sim crate that derives lumped physics from any S223 topology |
| CDL crates | Use published `cdl-model`, `cdl-cxf`, `cdl-blocks`, `cdl-exec` from crates.io; all new code (incl. a `.mo` writer) stays in this repo |

### What exploration established

- **Reusable as-is**: `cdl-model` typed composite construction (`BlockClass`, `Instance`, `Connection`,
  `Document`), `cxf::to_json` / `core_library()`, `cdl_exec::Program::compile` — all wasm32-clean.
- **Conventions to copy from ace-cdl-explorer**: thin `*-wasm` crate passing JSON strings; `ts-rs`
  generated TS types with a CI drift check; `scripts/check-core-dependencies.py` boundary rule;
  `#![deny(missing_docs)]`, MSRV 1.85; `plans/` WP format (Goal / Tasks checkboxes / Acceptance / Risks).
- **Conventions to copy from the two Vue portals**: Vue 3 + Vite + TS static app, hash routing without
  vue-router, vendored `ace` `system.css` tokens (dark shell, Montserrat / Source Sans 3), eyebrow +
  lesson structure with source/basis labels, revisioned JSON quiz bank (15-question rounds, generated
  review files with `--check`), email/consent gate + Google Apps Script receiver, `llms.txt` /
  `capabilities.json`, versioned project schema with frozen fixtures and migrations, diagnostics with
  `code` + `targets[]` that focus the canvas, deploy from a `deploy` branch to GitHub Pages.
- **Must be built new**: interactive canvas (bacnet's "editor" is forms + auto-layout preview; the
  nearest precedent is cdl-explorer's `GraphEditor.vue` + `lib/graphRouting.ts`), a P&ID symbol library
  (hmi-primer graphics are hand-drawn inline SVG; only its ISA-101 `svg-*` class vocabulary and
  neutral palette carry over), any RDF/SHACL/223 code, a `.mo` writer, composable physics.

## Files to create (all in `docs/plans/`, each under 500 lines)

1. **`README.md` — master roadmap**
   - Purpose, audience, the "decisions already made" table above, glossary of repo terms.
   - Target architecture: Cargo workspace at root + `web/`; crate map with one-way dependencies.
   - Cross-team **contracts** (the only things teams must agree on): `pid-project-v1` JSON schema,
     the WASM API surface, the `Diagnostic {code, severity, message, targets[]}` shape, the generated
     scene / FDD / CDL artifact shapes, the reference example, glossary term ids.
   - Milestone table M0–M5 with per-team deliverables and a joint exit demo for each.
   - Dependency graph, rules that apply to every package (gate green, native + wasm32 builds,
     squash-merge, 500-line limit, original prose only / no standard text reproduced), risk register,
     open decisions.
2. **`01-rust-crates.md` — Workstream A** (packages A0–A11)
3. **`02-web-app.md` — Workstream B** (packages B0–B9)
4. **`03-learning-content.md` — Workstream C** (packages C0–C6)

Each work package uses the cdl-explorer format: `**Depends on / Size / Milestone**` header, Goal,
Design or proposed public API, `- [ ]` Tasks naming concrete files, measurable Acceptance, Risks.

## Architecture the workplans will specify

```
crates/
  s223-rdf        RDF store (in-memory), Turtle + JSON-LD I/O, SPARQL, namespaces, pinned ontology bundle
  s223-shacl      SHACL Core + SPARQL constraints + rule inference over s223-rdf
  s223-model      typed read/build views over the graph (Equipment, ConnectionPoint, Connection,
                  Medium, Property, Sensor, FunctionBlock, System) + equipment template catalog
  pid-model       editor document (pid-project-v1), migrations, compile -> S223 graph, diagnostics
  brick-view      S223 -> Brick mapping/inference; Brick container classes; presentation queries
  s223-graphics   S223 graph -> graphic scene (symbols, routed lines, point bindings) -> SVG
  s223-fdd        topology-matched rule templates -> bound rules; evaluator over point series
  s223-cdl        S223 FunctionBlocks + topology -> cdl_model::Document -> CXF (via cdl-cxf)
  cdl-modelica    cdl_model::Document -> Modelica/CDL .mo text (new; does not exist upstream)
  s223-plant-sim  lumped air/water mass+energy model derived from topology; closes loop with cdl-exec
  s223-wasm       cdylib boundary, JSON strings in/out, ts-rs types   (publish = false)
  s223-cli        validate / convert / generate, used by CI conformance  (not wasm)
web/              Vue 3 + Vite + TS portal: Learn, Editor, Generated views, Glossary, Quiz
```

Core idea the docs will state plainly: the editor document is the source; `pid-model` compiles it
to an S223 graph; SHACL inference completes it; **Brick is a derived presentation layer** (containers
in the editor, collapsed "what an operator sees" view); **CDL attaches through `s223:FunctionBlock`**
whose inputs/outputs are S223 properties and whose implementation is a CDL class IRI.

Reference example used by every team and every lesson: single-duct VAV AHU (mixing box, filter,
chilled-water coil + valve, supply fan, sensors) fed by a small chilled-water loop, serving one VAV
box and zone.

## Milestones (same six gates in all three workplans)

| # | Gate | A: Rust | B: Web | C: Learning |
| --- | --- | --- | --- | --- |
| M0 | Foundations + spikes | Workspace, CI, ontology pin, **RDF+SHACL-in-WASM spike with go/no-go** | App shell, vendored tokens, canvas spike | Curriculum outline, source/citation policy, reference example spec |
| M1 | Walking skeleton | `s223-rdf`, `s223-model`, `pid-model` compile + Turtle export, wasm v0 | Canvas: palette, place, connect, pan/zoom, undo, autosave; Turtle panel | Lessons 1–3, first glossary terms |
| M2 | Valid + Brick | `s223-shacl` validation + inference, `brick-view`, Turtle import | Diagnostics focus, Brick containers, S223/Brick view toggle, inspector | Lessons 4–6, glossary complete for core |
| M3 | Graphics + FDD | `s223-graphics`, `s223-fdd` | Symbol library, generated graphic view, FDD panel | Lessons 7–8, quiz bank first 30 |
| M4 | CDL + closed loop | `s223-cdl`, `cdl-modelica`, `s223-plant-sim` | Function-block wiring, CDL/CXF/.mo export, run + trends, worker | Lessons 9–10, guided labs tied to examples |
| M5 | Launch | Perf/size budget, CLI, docs, optional crates.io | A11y, Playwright, agent-facing files, Pages deploy | Quiz 60+, review files, quiz receiver, content QA |

## Risks the docs will call out (not hide)

- **SHACL in Rust/WASM is the biggest unknown.** S223 leans on SHACL-AF rules and SPARQL-based
  constraints. I have not verified that any existing Rust SHACL crate covers that or builds for
  wasm32, so A0 is a time-boxed spike with explicit criteria (official shapes load, inferred
  `connectedTo` etc. match a reference validator on the published example models, bundle size and
  validation time within a stated budget) and a fallback: a focused in-repo engine over the SPARQL
  layer. Nothing downstream may depend on SHACL before the spike's verdict.
- Ontology/standard facts (namespace IRI, class and property names, ontology source and version)
  get pinned and verified in M0 rather than assumed; clause citations need a licensed copy of the
  standard, kept local like hmi-primer's PDF.
- Composable physics scope creep: `s223-plant-sim` supports a fixed list of equipment types;
  unsupported topologies produce diagnostics, not wrong numbers.
- WASM size/startup with a bundled ontology; mitigated by a worker, lazy load and a size budget.

## Open decisions the README will list for you (not blocking the docs)

1. Frontend tooling: siblings use plain CSS and no ESLint/Prettier; your global standard says
   SCSS + ESLint + Prettier. Proposed: keep the vendored `system.css` tokens for visual parity and add
   SCSS/ESLint/Prettier for app code.
2. Repo/product name and Pages URL; whether crates are published to crates.io.
3. Brick version to pin; which G36 sequences back the reference example's function blocks.

## Verification (of this documentation task)

- All four files exist under `docs/plans/`, each under 500 lines (`wc -l`).
- Every package id referenced in a "Depends on" line or the README milestone table exists in the
  named file (grep cross-check), and every milestone has an entry in all three workstreams.
- Every contract named in the README is produced by exactly one package and consumed by named ones.
- Relative links between the four files resolve.
