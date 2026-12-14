# Workstream C — learning material and practice

This implementation plan follows [the source plan](source-plan.md) and the
[shared roadmap](README.md). Content is original explanation, not standard text.
C0–C6 authored material is aligned with the supported A9 network scope and current
physical-AHU reference model. The updated source gate is recorded separately from
the root/B-owned final rebuilt physical-AHU browser and hosted gates. Their prior
System-only successes are historical evidence, not proof of this changed source.
Passing a content schema check is not proof that its technical claims are right.

## C0 — Curriculum, sources and reference model
**Depends on:** none. **Size:** M. **Milestone:** M0.
Goal: define a trustworthy ten-lesson progression and stable source/term IDs.
- [x] Publish `docs/content-source-policy.md` and `web/src/data/sources.ts` with
  reviewed primary URLs and explicit ontology/application/educational basis.
- [x] Align lessons and guided labs with `examples/single-duct-vav.json`.
- [x] Record the verified `s223:Function` mapping correction; never present the
  editor's FunctionBlock name as a defined S223 class.
Acceptance: every authored technical claim has a reviewed basis; no unverified
clause citations or copied standard prose. Risks: current and draft vocabulary
changes, inaccessible licensed standard.

## C1 — Foundations, topology and first glossary
**Depends on:** C0, A3, B1. **Size:** M. **Milestone:** M1.
Goal: explain RDF identifiers, equipment, connection points, media and topology.
- [x] Author lessons 1–3 in `web/src/data/lessons.ts`.
- [x] Establish stable glossary IDs in `web/src/data/glossary.ts`.
Acceptance: learner can identify an equipment/port/connection in the shared
example and export an actual Turtle model. Risks: confusing drawing coordinates
with semantic connectivity.

## C2 — Validation, properties and Brick
**Depends on:** C1; live validation labs also require A4/B3. **Size:** M. **Milestone:** M2.
Goal: explain structural checks versus SHACL validation/inference, observations,
quantity kinds and units, and derived Brick presentation.
- [x] Author lessons 4–6 and complete the core glossary.
- [x] Cross-link lesson term IDs and glossary lesson IDs.
Acceptance: readers distinguish assertion/inference, failed checks/incomplete
checks, property/sensor, and S223 source versus Brick view. Risks: mistaking an empty or inapplicable report for a validated building model.

## C3 — Generated graphics, FDD and initial practice
**Depends on:** C2; live generation requires A6/A7/B5/B6. **Size:** M. **Milestone:** M3.
Goal: teach point bindings, topology-bound rules, prerequisites and missing data.
- [x] Author lessons 7–8 and at least 30 reviewed revisioned questions.
- [x] Trace implemented generated views to graph evidence and distinguish
  supported mappings, unknown analytics and field-operation claims.
Acceptance: explanations trace a graphic/rule back to graph resources and
recognize missing-data outcomes instead of labeling them healthy. Risks: turning
an educational rule into an unsupported commissioning claim.

## C4 — CDL, physical simulation and guided labs
**Depends on:** C3; complete live labs require A8/A9/B7. **Size:** L. **Milestone:** M4.
Goal: connect S223 Functions/property bindings to CDL artifacts and a physical loop.
- [x] Author lessons 9–10 and five guided labs in `web/src/data/labs.ts`.
- [x] Name actual reference equipment/property IDs and expected observations.
- [x] Reproduce topology, RDF exchange, SHACL artifacts, graph-derived outputs
  and perturbed closed-loop reference simulation in actual Chromium workers.
- [x] Complete the joint A9/C rebuilt-module browser gate for the revised branched
  lab: explicit air split perturbation, property traces, local ledgers and boundaries.
  The prior System-only browser reproduction passed in development, production,
  and the hosted portal; see `verification/release-live.json`.
Acceptance: labs are repeatable in the portal, distinguish model/controller/plant,
and identify unsupported topologies. Risks: suggesting current functionality that
has not passed its actual runtime gate.

## C5 — Quiz bank, review artifacts and results receiver
**Depends on:** C0, C1, C2, C3, C4, B8. **Size:** L. **Milestone:** M5.
Goal: provide 60+ varied reviewed questions and durable consent-gated results.
- [x] Publish `web/src/data/questions.json` with stable IDs, positive revisions,
  four choices, explanation, source IDs and lesson IDs.
- [x] Generate HTML/CSV review files with `scripts/quiz-review.mjs --check`.
- [x] Implement dedicated `integrations/google-apps-script/` receiver with payload
  validation, consent checks, deduplication and readable acknowledgement.
- [x] Mock-test receiver success/failure/deduplication without remote writes.
Acceptance: 15-question rounds exercise all 93 questions; revised meaning has
individual revision updates and bank release 6. Mocked remote delivery requires a
matching readable reply. Local-only use remains available. The user-deployed current-sheet-only receiver
has real browser acknowledgement/duplicate evidence; hosted portal delivery is
covered by the root-owned release gate.
Risks: duplicate submissions, misleading storage confirmations, stale revisions.

## C6 — Content QA and launch evidence
**Depends on:** C1, C2, C3, C4, C5, B9. **Size:** M. **Milestone:** M5.
Goal: verify the learning portal as a reader sees it.
- [x] Add cross-reference/bank validation in `web/tests/content.test.ts`.
- [x] Build the app and exercise lesson/glossary/lab/quiz routes in Chromium.
- [x] Review questions and explanations independently of schema validation.
- [x] Record verification and exact remaining external/runtime gates in
  `verification/c-learning-content.md`.
Acceptance: all lesson/term/source links resolve, quiz reviews match the bank,
no empty content routes, runtime workflows match the teaching, and C evidence is current. Hosted launch and current-sheet-only receiver delivery also pass; their evidence is recorded independently of content checks in `verification/release-live.json`. Risks: a green schema test hiding factual mistakes.

## Final physical-assembly alignment

- Ten lessons, 87 glossary terms, five labs and 93 questions remain cross-linked.
- Default AHU is physical AirHandlingUnit Equipment with eight direct contained
  components, including its valve; the branch has sixteen including both valves.
  Child interfaces map to AHU boundary ports. Pump, VAV and served zone stay outside.
- Logical System/hasMember remains separately supported in the retained system-only
  example. AirHandlingUnit is not a subclass of System; visual framing proves neither
  containment nor membership without the corresponding graph relationship.
- Reference measured temperature, setpoint and Function host belong to physical AHU;
  branch measurements belong to fan/fan-2 and control hosts remain AHU.
- Brick AHU/hasPart is graph-derived, without manual Brick containers.
- Bank 5 revises only `editor-construct-boundary` to revision 3.
- Current native profile checks report reference 236 and branched 428 inferred
  triples, zero findings. Independent oracles and rebuilt browser/hosting gates are
  root-owned and must be recorded separately from source/content checks.

## Follow-up: standards and vision review (2026-12-03)

Current implementation evidence is recorded per requirement in the [follow-up ledger](../../verification/followups/requirements.json) and [completion audit](../../verification/followups/final-evidence-audit.md). Checked implementation items do not grant the separate package acceptance or practitioner/reviewer gates. Earlier baseline evidence below retains its original snapshot scope.


The same review found the content honest about the tool's limits but teaching the
tool more than Standard 223. C7–C10 reopen that scope; see A12–A19 in the
[Rust plan](01-rust-crates.md), B10–B16 in the [web plan](02-web-app.md) and gates
M6–M8 in the [roadmap](README.md).

### C7 — Accuracy corrections
**Depends on:** none. **Size:** S. **Milestone:** M6.
- [x] Lesson 6: Brick deprecated `brick:Space` and `brick:HVAC_Zone` in 1.4.0, not 1.5.0, per the pinned file.
- [x] Glossary "connection point": direction is the ConnectionPoint class; `hasRole` means roles such as heating or supply.
- [x] Glossary: define CDL as the control language and add CXF as its exchange format.
- [x] Lesson 10: remove "multiple AHU, zone, and pump controllers" until A15 delivers them.
- [x] `model-basis.html`: remove "built from published CDL blocks" until A15 emits standard blocks.
- [x] Name the S223 source consistently as the open223.info publication of the Standard 223 model at the pinned commit, which is the accepted source.
- [x] Lesson 6 summary: state what the Brick projection omits (Points, equipment-level feeds) until A17 lands.
- [x] Remove hard-coded inferred-triple counts from prose; reconcile the bank release number across `docs/quiz-content-review.md` and `content.ts`.
Acceptance: every corrected statement cites the pinned file line or source that supports it.

Verified 2026-12-03: all 33 source/unit checks and 93-question review drift pass;
an independent lower-cost review found no factual defect. Correction-by-correction
pinned-file/source-line witnesses are in [the C follow-up ledger](../../verification/c-followups.md).
The requested omission disclosure is qualified by actual code: equipment-level
feeds exist for mapped owners, while Points and unsupported paths/classes remain
incomplete. The original review premise is preserved above for traceability.
Glossary count is 64; question meanings and bank release 5 are unchanged.

### C8 — Curriculum centred on Standard 223
**Depends on:** A12, A13. **Size:** L. **Milestone:** M8.
Goal: a learner finishes knowing the standard, not this tool's internals.
- [x] Opening lesson: what Standard 223 is, its edition and status, what conformance means, and how it relates to Brick, REC, Haystack and BACnet.
- [x] Add or expand: ConnectionPoint classes and `hasMedium`; inferred relations (`cnx`, `connectedTo`, `connectsThrough`); media, constituents and mixtures; roles, aspects and enumeration kinds; quantifiable versus enumerated properties; actuators; Controller and `executes`; Zone versus DomainSpace versus PhysicalSpace; external references and BACnet; authoring workflow, templates and BuildingMOTIF.
- [x] Brick lesson: Brick 1.4+ alignment with 223, Brick's 223 extension, Points and `hasPoint`, Brick classes as containers (after B11).
- [x] CDL lesson: Standard 231P, CXF, elementary versus composite blocks, how a Function references a block (after A15); 231 as used by ace-cdl-explorer. Guideline 36 is deferred and stays a one-line disclaimer.
- [x] FDD lesson rewritten around the A16 rule library.
- [x] Every lesson carries at least one Turtle snippet from the emitted reference graph, one figure and one worked example; move solver internals from lesson 10 to `model-basis.html`.
- [x] Remove verification-memo language ("production engine", "usability gate", "retained example") from learner prose.
- [x] Cite S223 by open223.info page and ontology term, and 231 by the ace-cdl-explorer vocabulary; no clause-level citations are required.
Acceptance: an S223 practitioner reviews the curriculum outline and each lesson; every S223 term in prose resolves in the pinned ontology.

Authored/source checkpoint 2026-12-03: ten lessons/30 stable sections, 87 terms,
ten actual-reference excerpts/figures/worked examples and five supplemental
inferred/report/plant excerpts are implemented. Exact source-stage and remaining
feature integration, browser and practitioner gates are in
[the authoring record](../../verification/c8-authoring.md). The concrete
`docs/curriculum-review.html` bundle is ready for review; no practitioner acceptance
is recorded. A15/A16/A17/A18-specific examples remain open below the general teaching.

### C9 — Quiz bank rebalance
**Depends on:** C8. **Size:** M. **Milestone:** M8.
- [x] Rewrite choices so answer length does not cue the key; the review reported the keyed answer is the longest choice in 86 of 93 items (recount before acting). Add this as a drift check.
- [x] Replace implausible distractors.
- [x] Raise S223 coverage; about 16 of 93 items mention an S223 term and none test connection-point classes, `hasMedium`, inferred relations, roles, Zone or external references.
- [x] Remove or re-home items that test material no lesson teaches, items about this project's own process, and near-duplicates.
- [x] Fix keys that contradict the tool (`fdd-units`, `graphic-derived-route`) or align the tool via A16/B13.
- [x] Correct lesson tags and source attributions (thermal questions cite the CDL source).
Acceptance: every question maps to a lesson section that teaches it; the answer-length check passes.

Bank6 source freeze 2026-12-03: coordinator reviewed/repaired all93 questions,
with exact section/topic/difficulty/source maps, 34 revised retained IDs and59 new
IDs. Independent all93 factual review completed; its five flags were resolved
with15 revision increments and substantive alternative rewrites. Strict-longest
keys23/81eligible and strict-shortest24/81eligible pass the35% cap and exact
one-sided binomial p>=.01 gate.51 unit checks and rich review drift pass. Broader
feature/runtime and practitioner gates remain distinct from these C9 source checks. Initial unverified applied keys/metrics were rejected; see
[coordinator evidence](../../verification/c9-coordinator-review.md).

### C10 — Labs and examples for the new scope
**Depends on:** A15, A16, B11, B12. **Size:** M. **Milestone:** M8.
- [x] Lab: compose an AHU inside a Brick container and compare the S223 and Brick views.
- [x] Lab: wire a two-block CDL sequence and read its Functions in the Turtle.
- [x] Lab: inject a fault and trace the FDD rule back to the graph pattern that bound it.
- [x] Lab: import a published S223 model and generate its artifacts.
- [x] Example projects for the A13 plants with lesson cross-links.
Acceptance: each lab is reproduced from a clean browser profile by someone who did not write it.


Local implementation checkpoint: all five C10 flows are now actual learner-facing
lab cards with current controls and exact resources; total lab count10. The
current worker/browser gate6/6 and exported-graph preservation proof are in
[verification/c10-browser.md](../../verification/c10-browser.md). Checkboxes above
record implementation, not the acceptance sentence: independent-person lab
reproduction and S223 practitioner review remain unfulfilled human requirements.

## Second review pass (2026-12-03, about 15:00, uncommitted working tree)

C7 and C9's main fixes hold: every named S223 term but one resolves in the pinned
ontology, all 15 Turtle excerpts parse and match their source, and the keyed answer
is the longest choice in 23 of 93 questions. No key was found wrong.

### C11 — Content corrections, second pass
**Depends on:** none. **Size:** S. **Milestone:** M6.
- [x] Lesson 2: "a Wire for electricity" should be `s223:Conductor`; there is no `s223:Wire`.
- [x] Lesson 1 and question `standard-status-edition`: "a 1.0 namespace" should be "a 1.0 ontology IRI"; the namespace is `http://data.ashrae.org/standard223#`.
- [x] Glossary DomainSpace: it is a portion of a PhysicalSpace served by a domain, not a representation of the domain.
- [x] Lab 5 control names do not match the UI (Import RDF, Import source, Export Turtle); `labs.ts` still says the Brick projection omits flows through Junctions and mentions only `hasPart`.
- [x] Glossary System points to a system-only example the editor cannot load.
- [x] Lesson 6: state what this portal's Brick projection does and does not do; check the "connection modeling introduced in 1.4" sentence against Brick's release notes.

### C12 — Depth and quiz quality, second pass
**Depends on:** C11. **Size:** M. **Milestone:** M8.
- [x] Opening lesson (C8, ticked): it never says "ASHRAE", gives no title, edition or status, and does not explain conformance.
- [x] Topic depth (C8, ticked): enumeration kinds, aspects, the concrete enumerated property classes, actuators, Controller/`executes`, templates and BuildingMOTIF are one sentence or glossary-only. Add a Turtle excerpt for `hasRole` and `executes`, which the reference graph contains.
- [x] Turtle excerpts: lessons 3, 6 and 8 repeat the same `contains` triples; the Brick lesson shows no Brick triple and the FDD lesson no rule or query. Replace the "Emitted source: verification/corpus/…" caption with learner wording.
- [x] Quiz: absolute words (only, every, all, must, any) appear in 72 of 279 distractors and 2 of 93 keys; rebalance and add this to the drift check alongside answer length.
- [x] Quiz: about eight items still have implausible distractors, five clusters are near-duplicates, and `hasSetpoint`/`hasMedium` are never the tested fact. Sources are attributed per section, so FDD items cite QUDT.
- [x] Remove the remaining solver-internal glossary entries and memo phrases; about a quarter of lesson sentences are disclaimers.
- [x] C10 former drafts promoted to five actual browser-proven learner cards; human acceptance remains open (see `verification/c10-browser.md`).


Source implementation checkpoint: C11 and the authored C12 corrections are checked
below as source changes, not practitioner acceptance. Evidence and remaining
changed-item/runtime gates are in `verification/c12-source-checkpoint.md`.
The real C10 authoring/APAR/import flows now have agent browser reproduction.
Independent-person reproduction and practitioner acceptance remain open.

## Independent graphics / published CDL source checkpoint

Owner steering makes generated P&ID topology, geometry and engineering glyphs an
independent RDF product, never an editor-coordinate or authored-waypoint rerender.
Lesson7, the graphic/geometry definitions, worked example and two revisioned
questions now teach that boundary. Root-reported native invariance/frame/CP tests
are source-stage evidence; current System-only and actual WASM/editor defects
remain separate runtime acceptance work.

The four accepted CDL crates are now published/pinned at0.2.0. Source identity and
C10 dependency notes reflect that publication is resolved. Native registry/wiring
and writer witnesses do not complete four-sequence physics, external translation
or full-browser acceptance. C8 final source/feature reconciliation, C10 actual labs,
practitioner and independent-person acceptance remain open.


## Final local follow-up checkpoint

All155 numbered implementation requirements across26 packages now have recorded
verification. The final Rust1.85-built module passes105 production browser checks
(zero failures/flakes; one separately verified dev-fixture skip) and48 web units.
ACE upstream identity, full frame labels/padding, transformed routing/gestures,
blank Brick/CDL authoring, twelve external artifact cases and56 physical traces
are recorded in the [final audit](../../verification/followups/final-evidence-audit.md).
This supersedes earlier pending/failing integration summaries without deleting
their history. C8 practitioner curriculum review and the explicitly human C10
acceptance remain separate and outstanding; no publication/deployment is claimed.

## Third review pass (2026-12-04, about 15:40, uncommitted working tree)

No factual error was found against the pinned ontology, C11 holds, the quiz
absolute-word cue is gone and a blind sample of 25 matched every key. Depth is the
remaining gap.

### C13 — Depth, third pass

- [x] Teach inference and conformance: S223 inference is SHACL rules, which relations are asserted versus derived (`connectedFrom`, `connected`, `connectedThrough`, `cnx`), and that validation runs on the inferred graph.
- [x] Opening lesson states the standard's scope, publisher and status directly instead of a provenance hedge (`lessons.ts:12`; quiz item `standard-status-edition`).
- [x] Sections carry real depth: 29 of 30 are 83–159 words. Expand BuildingMOTIF/templates, EnumerationKind, aspects, Controller, media constituents, external references, Haystack/REC, and Brick classes as containers as a concept.
- [x] Lesson 9 says any Equipment may `executes`, matching its excerpt (`lessons.ts:129`); aspects lesson has an example with `hasAspect`; differential sensors mention `qudt:isDeltaQuantity`.
- [x] Turtle excerpts: drop unused prefixes, stop repeating the same triples across lessons, add `hasAspect`, `composedOf` and TriG examples, give lesson 8 a rule or query.
- [x] Glossary gains entries for `contains`, `hasMedium`, `hasProperty`, `hasRole`, `hasAspect`, `hasSetpoint`, `executes`, `hasConnectionPoint`, `connectsAt`, the ConnectionPoint subclasses, QuantifiableProperty and its subclasses, Duct/Pipe/Conductor, ExternalReference; tool-internal entries move out.
- [x] Quiz: replace implausible distractors (cue wording in 63 of 279 distractors against 2 of 93 keys), merge repeated themes, cover untested vocabulary, reduce the 27 of 93 items on tool lessons.
- [ ] Lab `lab-two-block-control` label matches the UI ("{label} parameters"); labs reproduced by a person.


#### C13 source implementation checkpoint

Thirty sections now contain224–356 words of conceptual teaching, with concrete
modeling choices and worked reasoning. The glossary has108 concepts, including
the requested S223 relationship and class names; two private authoring terms
were removed to the application-terminology record. All ten primary emitted
reference snippets are source-verified, have disjoint assertion sets and use
only needed prefixes. Seven inferred/report/plant snippets and four additional
typed examples distinguish Turtle, TriG and an executable SPARQL query; the
query returns four actual temperature observations over captured assertions,
inferred additions and the pinned class hierarchy.

Bank7 keeps93 questions, revises27 retained items and replaces ten repeated
tool/view items with missing S223 distinctions. Lessons7/9/10 account for18
questions rather than27, with at least six items per lesson. Length and
conditional wording-cue gates pass. Eighteen scoped content/quiz checks pass.
Detailed source identities and limits are in
`verification/c13-third-pass/result.json`; this is a source implementation
checkpoint, not the final integrated browser or practitioner acceptance.

The two-block lab now describes the actual dynamic ‘block label parameters’
heading. The Brick recipe lab is reconciled with the new basic ventilation
assembly contract and requires final browser reproduction once that native
preset is integrated. Human lab reproduction and practitioner review remain
separate; no person’s acceptance is inferred from these source checks.

#### Final third-pass integration checkpoint

The seven technical C13 checklist entries are checked against the source,
typed-example, ontology-term, integrated rendering and question-review receipts.
The independent changed-item review records 37 derived answers matching the keys
and 52 bounded checks; it is an agent review, not a practitioner credential.
The two-block lab parameter heading now matches the UI. C13.8 remains unchecked
because independent human lab reproduction and practitioner review have not
been supplied. The rendered curriculum review remains `docs/curriculum-review.html`.

## Fourth review pass (2026-12-07, about 09:05, uncommitted working tree)

Depth is delivered: 7,959 words, sections of 224–356 words, inference and
conformance taught, 21 clean excerpts, and a blind sample of 30 quiz items matched
every key. The receiver still complies with the current-sheet-only rule.

### C14 — Accuracy and focus, fourth pass

- [x] Owner states the standard's publication status; `lessons.ts:15` is then written without the "223P… proposed" hedge and gives the full ontology IRI. The C13 tick for this is not supported.
- [x] Lesson 6 teaches the pinned Brick–223 alignment (`s223tobrick:translatesTo`) and marks the portal's Zone and DomainSpace mapping (`lessons.ts:101`) as this portal's choice.
- [x] Correct: `isDeltaQuantity` is required with `hasReferenceLocation` (`lesson-depth.json:56`); QuantifiableProperty glossary entry (`glossary.ts:103`); quiz item `quantifiable-observable-actuatable` (two choices are one pair reversed); `ns1:` prefix in `lesson-supplements.json:24`; "Exact pinned-model fragment" caption.
- [x] More of the text is about Standard 223: 101 of 492 sentences name an S223 term, and lessons 4, 7, 8 and 10 are under 10 %. Drop the repeated "X is not Y" closers.
- [x] Teach the remaining inference rules: medium through `mapsTo`, `Aspect-Setpoint` from `hasSetpoint`, inferred `hasObservationLocation` and `hasDomain`, coil roles, inverse rules, and `mapsTo` XOR `connectsThrough`.
- [x] Glossary gains `observes`, `hasObservationLocation`, `actuates`, `actuatedByProperty`, `hasInput`/`hasOutput`, `hasDomain`, `hasZone`, `hasDomainSpace`, `encloses`, `hasBoundaryConnectionPoint`, `hasOptionalConnectionPoint`, conformance; remaining tool-internal entries move out.
- [x] Quiz asks learners to read Turtle and identify derived triples; category-error distractors are replaced.

Fourth-pass implementation follow-up: see the [rendered review bundle](../../verification/fourth-pass/review.html) and [requirement ledger](../../verification/fourth-pass/requirements.json) for terminal evidence. All technical findings are verified; A28.8 remains partial solely for the requested human comparison of APAR thresholds against the paper. Publication is owner-confirmed and independently supported by ASHRAE’s December 4 notice for ANSI/ASHRAE Standard 223-2026. Earlier review paragraphs describe the audit snapshot, not current implementation.

## Fifth review pass: carrying the core point (2026-12-11, uncommitted working tree)

No lesson, lab, glossary entry or landing copy states that one model drives
simulation, control, HMI and analytics with a little added context each. C14's
accuracy corrections hold except one quiz item.

### C15 — Curriculum around one model, many layers

- [x] State the point in the hero and lesson 1, with a "layer reads / layer adds" table and a concrete "before vs. after" contrast (flat BAS point name `AHU1_SAT` or ambiguous tags vs. an S223 path `Sensor -> observes -> Property <- hasProperty <- ConnectionPoint(Outlet)`) showing why point-list guessing breaks down across buildings.
- [x] Add a "one sensor, five uses" trace following the supply-air temperature through control, simulation, HMI, APAR and Brick; use one running model for every excerpt (lesson 8, lesson 10 and the Brick supplement drift to other entities).
- [x] Reorder: one model, many uses; things and connections; assemblies and spaces; points; checking the model; then one lesson per layer in order of added context (HMI, Brick, analytics, simulation, control), each opening with "reads / adds"; close with "change one triple, watch the layers". Preserve or deliberately migrate stable `lesson-1`..`lesson-10` URL hashes, saved `ace-s223-progress-v1` IDs and quiz `sectionIds` mappings during the reorder.
- [x] Embed live WASM micro-interactions beyond Lesson 4 (`LessonSectionContent.vue` / `LessonValidationDemo.vue`): e.g., an Asserted vs. Inferred toggle (`connectedTo` / `hasDomain`) in the modeling lessons and a live "change one triple, watch the layers" widget in the closing lesson so learners test cause-and-effect in place.
- [x] Labs that change the model and observe a layer: move the supply sensor's observation location; delete `hasSetpoint`; change only a PI parameter (model unchanged); change only the simulation request (model unchanged). Labs deep-link to the example and layer.
- [x] Quiz items on cross-layer reuse (none today): which triple several layers depend on, what must be added for a layer, what breaks if a triple is removed; keep all new/reordered items passing `quiz:quality:check`.
- [x] Tone: invite exploration. 21 % of sentences are negations and 8 of 10 labs end on a disclaimer step; keep one scope note.
- [x] Fix `questions.json:5` (`standard-status-edition`), which still calls the standard "223P… proposed" against the corrected lesson.

## Guideline 36 generated control (owner direction, 2026-12-12)

### C16 — Teaching control from the model

- [x] The control lesson's "reads / adds" (C15) becomes: reads the equipment configuration and required points; adds designer-provided values. Authored blocks are taught as the path for everything else.
- [x] Explain how a configuration is recognised from S223 facts, and how trim-and-respond requests follow the same connections the HMI and Brick views use.
- [x] A lab: add a reheat coil or remove a required sensor and watch the generated sequence and its coverage change.
- [x] State which Guideline 36 sequences and edition are implemented and what is not; remove the earlier "does not claim Guideline 36" disclaimers where they no longer hold. Quote the guideline only within what its licence allows.

Fifth-pass acceptance checkpoint (2026-12-12): all 12 original C15/C16 requirements have scoped evidence in `verification/fifth-pass/learning/acceptance-audit.json`. Four model/context lab workflows and the exact required-Sensor deletion/repair lab have terminal browser receipts. The final native capture contains 675 asserted triples from one running model, and its runtime assets are byte-identical to the production build. Fourteen focused content tests and the 101-question quality, assembly and review checks pass. Human practitioner approval is not inferred from agent or automated review.

## Sixth review pass: fifth-pass ticks checked (2026-12-12, uncommitted working tree)

What holds: the point is in the hero and lesson 1 with the reads/adds table and
the `AHU1_SAT` contrast; the S223 path is correct against the pin; all 63 excerpt
triples are in the 675-triple running model; lesson order and ids; 101 questions
with no wrong key found and six sound cross-layer items; no "223P proposed"
wording; no lab ends on a disclaimer; recognition and trim-and-respond are
described as the code does them. No S223, Brick or APAR errors found.

### C17 — One story, current labs

- [x] One model carries the story. The running AHU has authored control and is not a recognised configuration, so generated control needs a second example, and both hero buttons open that one. Make the running model a recognised Guideline 36 configuration, or say plainly that there are two and why.
- [x] Guideline 36 edition statement is wrong: `lessons-v2.json:1191` and `G36SourceScope.vue:4` say the AHU source uses "the general Guideline 36 designation"; the sources cite Sections 5.16.1, 5.16.2 and 5.1.14.3–4 of the May 2020 edition. The scope statement also omits the hand-written Guideline 36-2021 Addendum p fault evaluation in Analytics, which lesson 8 never mentions.
- [x] Control prose matches the running model: `lessons-v2.json:1162`, `:1104`, `:1127-1132` describe one Function with measured and setpoint inputs and the valve command as output; the model has `cooling-pi-hold`, `cooling-setpoint` and a separate `cooling-pi-enable` output. Remove drift at `:482` (hot-water example), `:705` (22 °C room observation) and `:887` (a query that is not rendered).
- [x] Ten of fifteen labs describe a UI that is gone: no "Generated" nav (`labs-v2.json:52,203`); "Mapped building view", "APAR rule library and evaluation", "APAR point series JSON", "APAR parameters JSON", "CDL artifacts", "Pinned ontology profile" exist in no layer; `lab-apar-evidence` cannot be done. Lesson numbers cited in `labs-v2.json:235,237` no longer match the displayed order.
- [x] Inference demo: it yields 15 inferred `connectedTo` and no inferred `hasDomain` (both are asserted); fix the prompt (`LessonInferenceDemo.vue:15`, `lessons-v2.json:355`) or the model.
- [x] "Change one triple" changes a triple that matters (move the observation location or remove `hasSetpoint`) in place; it only renames a label today.
- [x] "A little context" is shown with numbers that agree with the workspace once A32 fixes the counts (the table has none; the workspace says "You add: 95").
- [x] Guideline 36 lab: the delete dialog names Control; the UI and lab use the same name for room temperature ("TZon" vs "Measured room temperature"); the configuration card refreshes after Undo (still 18/19 twelve seconds later); add the reheat-coil path the lab promises.
- [x] `ModelWorkflow.vue:5` says "four connected uses"; the lessons teach five. PI fields read "proportional gain", not `k real`.
- [x] `hasDeadband` sits on the measured `supply-temp` in the running model (TTL line 487); the lesson and ontology put it on the setpoint. Fix the model.
- [x] Tone: lesson 8 is still about a third negations; define the measure so a reduction can be shown.

C17 follow-up checkpoint: all eleven technical items have scoped evidence in [the learning receipt](../../verification/sixth-pass/c17.md). Five actual-WASM lesson browser checks and the focused workspace delete/Undo/reheat lab check pass. The current capture contains 708 asserted triples and ten source-exact excerpts. Human practitioner and style acceptance remain separate.

## Seventh review pass: sixth-pass ticks checked (2026-12-12, later, uncommitted working tree)

What holds: control prose matches the running model; the inference prompt matches
the engine; "change one triple" moves an observation location with real engine
code; the Guideline 36 lab works end to end; five uses; `hasDeadband` on the
setpoint; a defined tone measure (lesson 8 at 21 %); 101 questions with no wrong
key found; no S223, Brick or APAR errors in about 30 spot checks.

### C18 — One model, honest numbers, labs that run

- [ ] Still two models: the hero, cards, tour and workspace open `guideline36-two-zone`; every excerpt, the table, the trace, both demos and 7 of 15 labs use `apar-instrumented-ahu`, which is recognised as single-zone with no generated sequence. `lessons-v2.json:50` says "Follow the instrumented AHU throughout" beside `:55` saying there are two. Move the lessons onto the recognised model.
- [ ] The reads/adds table matches the workspace but inherits A34's counts (Control 27 hides 22 blocks; generated Control 5 omits designer values; Analytics 38 against 14 read). Update with A34.
- [ ] `lab-apar-evidence` fails as written: "set Duration (s) to 3600" (`labs-v2.json:188`) is below the 5400 s occupied delay, so all 28 rules stay unknown. Also the Duration field's location and the "Mixed Temperature · temperature bias" target name.
- [ ] Other lab steps that cannot be done as written: "Engineering P&ID" (`:63`); "Single duct VAV", top-toolbar "Compile model" and "Semantic validation report" (`:13,14,38`); `lab-change-control-context` omits switching to Control and selecting `cooling-pi` (`:320`); "Measurement location" on `sat-sensor` (`:276`); Undo is inside collapsed Project actions.
- [ ] Guideline 36 statements: §5.1.14.3–4 belongs to TrimAndRespond only (`lessons-v2.json:1192`, `G36SourceScope.vue:4`; `data/g36/source-pin.json` calls them "operating modes sections"); state the imported AHU profile's limits (single damper, barometric relief, no freeze protection, 62.1 and 90.1); the Analytics panel should carry the "not checked by a person" note; state the economizer finding from A35 until it is resolved.
- [ ] Stale text: `questions.json:100` explanation ("changes one label triple"); `lessons-v2.json:356` ("derived hasDomain triples"); `:1042` (one Function); `:1206-1207` duplicate instruction, and `:1207` implies Control reacts when it stays 18/18; `:299` and alt `:317` ("separate System").
- [ ] Quiz items on what each layer adds and on the Guideline 36 scope; nine labs and about 70 questions were not walked in this pass.
