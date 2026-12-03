# Workstream C — current learning delivery and verification

Reviewed 2026-12-03 against the physical-AHU reference and branched source fixtures,
pinned ontology, semantic mapping contract and current editor controls. This
supersedes the previous System-only default description. Logical Systems remain
supported separately by `examples/system-only-air-handler.json`.

## Current authored content

- Ten original lessons, 63 stable glossary terms, five guided labs and 93 varied
  four-choice questions cover RDF identity, equipment/interfaces, topology,
  validation/inference, observations, qualified Brick/REC projection, graphics,
  FDD, official Functions/CDL and supported network physics.
- Bank release **5** changes only `editor-construct-boundary` to revision **3**:
  physical AirHandlingUnit containment uses `s223:contains`. Its correct answer
  stays at position 1 (zero-based). Logical System `hasMember` remains a distinct
  valid pattern. Existing revision-aware attempts and history semantics persist.
- Correct answer positions remain 25/28/21/19, with at least six linked questions
  per lesson. Deterministic HTML/CSV reviews reflect the current question revision.
- Source policy and catalog distinguish pinned vocabulary/specifications,
  community explanations and application behavior. No licensed standard clauses,
  invented S223 terms or unsupported ontology-equivalence claims are introduced.

## Physical assembly facts checked in source

- Reference `ahu` is `s223:AirHandlingUnit` Equipment with eight direct contained
  components, including its valve and mixing Junction. Branched `ahu` contains
  sixteen, including both valves. Pump, VAV and served space remain outside.
- Child connection points map to corresponding physical AHU boundary ports.
  Reference water enters through the mapped valve inlet and exits through the
  mapped coil outlet; the VAV/damper independently demonstrates contains/mapsTo.
  The visual frame represents the assembly; no synthetic display System is added.
- Reference `supply-temp` and setpoint belong to the AHU and the Function is hosted
  there. Its observation location resolves through the mapped fan outlet. Branch
  measurements belong to fan/fan-2; their setpoints and Function hosts remain AHU.
  Physical sensor observes/location semantics remain distinct from app bindings.
- Brick AHU/hasPart derives from containment, without manual Brick containers.
  Separately authored logical System/hasMember projects to Brick System/REC includes.
  AirHandlingUnit is not a System subclass. FDD supports both declared patterns.
- Native pinned-profile checks supplied by root currently report reference **236
  inferred / zero findings**, branch **428 / zero**. The reference independent oracle is complete; branch oracle, rebuilt
  WASM/browser and hosted proof for this physical-assembly release are root-owned;
  source checks do not substitute for them.

## Repeatable labs and interaction

Labs use **Load reference** and **Load branched example**, current inspector labels
and visible Editor/Generated controls. They separate layout from topology, inspect
physical containment and child mappings, download authored/inferred/report RDF,
trace generated Brick/P&ID/FDD/CDL evidence, perturb a branch split, and distinguish
editable Turtle recovery from arbitrary RDF preserved read-only. The reference
inferred-count instruction is 236. See [the lab record](c-labs-reproduction.md).

The supported simulator uses explicit signed air drivers/split weights/throughflows,
relative linear constant-head water conductance, per-node finite-volume states and
independent property-resolved controllers. Zone return and water reservoirs remain
prescribed boundaries. UA/Cmin is not effectiveness; coil heat is signed. Unsupported
components or inconsistent/underspecified inputs diagnose. These are educational
model results, not live building telemetry, commissioning or site performance proof.

Lesson/glossary deep links and source links remain linked by stable IDs. Quiz rounds
sample the complete bank and retain revision-aware progression. Remote submission
requires consent and a readable session-matched acknowledgement; retries preserve
identity. Local-only use remains available.

## Source gates and runtime evidence

Run from `web/`:

    npm test
    npm run quiz:review:check
    npm run build

The current bank-5 source gate passes **33/33** unit/client/receiver/content and
physical/logical authoring-layout checks, **93-question** HTML/CSV drift checking,
Vue type checking/production Vite build and `git diff --check`. Public metadata
counts/version match the exports. An independent gpt-6-luna reviewer checked
fixtures, contract, actual inspector labels, lessons, glossary, labs and quiz
meaning, found no factual defect and made no changes. The source index was refreshed.

The prior System-only content gate passed 24 tests, review drift and production
build; its 223/415 inference counts and 34-development/33-production browser results
are historical stage evidence. Current physical-assembly checks are recorded in the
final C handoff and root-owned release evidence, with no reuse of those older counts
as current graph expectations. See [release-live.json](release-live.json) for its
explicit source revision, rather than treating an earlier hosted success as proof
of the new source tree.

All authored C source files remain below 500 lines. The source index is refreshed
after meaningful edits. No commit, push, deployment or remote write is performed
by this focused C content batch.

## Receiver and release boundaries

The receiver remains version 1.2, bound-workbook-only with `@OnlyCurrentDoc` and
`spreadsheets.currentonly`; a missing binding fails diagnostically without broader
access. It is untouched by this batch. User-deployed browser acknowledgement and
duplicate evidence remains [receiver-live-delivery.json](receiver-live-delivery.json)
and [receiver-web-context.md](receiver-web-context.md), interpreted at the recorded
bank/source stage. Root owns current public metadata, hosted integration and release.
Modelica syntax evidence does not claim resolved external Buildings-library
compilation or numerical equivalence; educational controls do not claim G36 commissioning.
