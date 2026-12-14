# C7–C10 follow-up evidence ledger

Started 2026-12-03. This ledger records the reopened M6–M8 scope, not a claim that
prior release acceptance satisfied the later standards/vision review. User-added
plan requirements are preserved in `docs/plans/03-learning-content.md`.

## Status and next gates

| Package | Current status | Required completion evidence |
| --- | --- | --- |
| C7 accuracy | Complete: corrections, source/unit/review gate and independent lower-cost factual review pass | Line-cited claim audit below, current source tests and independent review |
| C8 curriculum | Authored/source-verified checkpoint; feature-specific examples/runtime/practitioner gates remain open | Ten standards-centred lessons; real emitted Turtle examples, figures and worked examples; ontology-term audit; actual S223 practitioner outline and lesson review |
| C9 quiz | Bank6 independently reviewed; five flags and shortest-cue issue resolved; feature/practitioner integration remains open | Per-question teaching-section/source mapping, plausible balanced distractors, revisions/bank update, measurable answer-length drift gate, reviewer evidence |
| C10 labs | Contract/design preparation; actual new flows await A15/A16/B11/B12 | New examples and four new lab flows reproduced from clean profiles by an independent person, with recorded outcomes |

C8 practitioner acceptance is **not evidenced**. No actual practitioner identity,
qualifications, dated outline review or lesson-by-lesson comments have been supplied.
An AI review or roleplay will not be recorded as that human acceptance. Independent
source work and implementation continue while this external review remains open.
C10's independent-person reproduction likewise requires real evidence; automated
browser regression and AI-authored reproduction alone do not establish that criterion.

## C7 statement-by-statement correction audit

Local source links identify the actual reviewed file/line. They are evidence for
this checkout; implementation line numbers may move as later packages land.

| Corrected statement and artifact | Witness | Result |
| --- | --- | --- |
| Lesson 6: Space and HVAC_Zone deprecation began in Brick 1.4.0; pinned file is 1.5.0 | [HVAC_Zone](../ontology/brick/Brick-only-1.5.0.ttl#L8981), [Space](../ontology/brick/Brick-only-1.5.0.ttl#L45431) both declare deprecatedInVersion 1.4.0, with their subsequent replacement assertions | Corrected |
| Glossary connection-point direction is expressed by a CP class, not hasRole | [ConnectionPoint](../ontology/223p.ttl#L9072), [Inlet](../ontology/223p.ttl#L9984), [Outlet](../ontology/223p.ttl#L9718), [Bidirectional](../ontology/223p.ttl#L8993); [hasRole](../ontology/223p.ttl#L8745) defines functional roles; [hasMedium](../ontology/223p.ttl#L10049) defines conveyed medium | Corrected |
| CDL is a language; CXF is its exchange representation, with a new stable cxf glossary entry | [Pinned cdl-cxf version](../Cargo.lock#L74); accepted ace-cdl-explorer [cxf README](../../ace-cdl-explorer/crates/cxf/README.md#L3) identifies compacted Control eXchange Format, [bundled source commit](../../ace-cdl-explorer/crates/cxf/README.md#L22); [core JSON-LD](../../ace-cdl-explorer/crates/cxf/resources/CXF-Core.jsonld#L71) uses S231 vocabulary | Corrected; glossary now 64; bank remains 5 because no question meaning changed |
| Lesson 10 no longer claims a general multi-AHU/zone/pump controller library | [Current control generator](../crates/s223-cdl/src/lib.rs#L57) supports the app-local supply-air function, [filter](../crates/s223-cdl/src/lib.rs#L79); network breadth is separate from controller-library breadth | Corrected pending A15 |
| Model basis no longer describes emitted controller as published standard-block composition | [Generator](../crates/s223-cdl/src/lib.rs#L89) loads the core but uses legacy aliases; [app composite](../crates/s223-cdl/src/lib.rs#L104) is application-specific | Corrected pending A15 conformance evidence |
| S223 source is named as accepted open223.info publication at the pinned commit | [Provenance](../ontology/PROVENANCE.md#L3), [snapshot URL and checksum](../ontology/PROVENANCE.md#L11); owner's accepted-source decision in [roadmap](../docs/plans/README.md) | Source catalog, lesson source names and model-basis wording corrected; no live-endpoint byte comparison claimed |
| Lesson 6 summary exposes partial projection | [Mapping table](../crates/brick-view/src/lib.rs#L125) has equipment/space classes but no Point mapping; [feed projection](../crates/brick-view/src/lib.rs#L245) follows mapped endpoints and [owner orientation](../crates/brick-view/src/lib.rs#L258); unmapped endpoints are omitted [here](../crates/brick-view/src/lib.rs#L273) | Corrected to no Points and gaps for unsupported classes/Junctions. Review premise that *all* equipment-level feeds are absent is not supported by current code; A17 still owns completeness/Points/container authoring |
| Learner prose no longer fixes inferred-triple counts; review memo matches bank 5 | [Report outputs](../web/src/data/lessons.ts#L22), [lab](../web/src/data/labs.ts#L6), [authoritative bank](../web/src/data/content.ts#L68) | Corrected; exact counts belong in versioned runtime evidence, not conceptual teaching |

## C9 baseline measurement

Recounted the current 93-item JSON bank before rewriting. The keyed answer is
strictly longest by character count in **86/93** questions, longest including ties
in **87/93**, and longest by word count including ties in **85/93**. The review's
86 figure is confirmed for the strict-character metric. This is a serious cue,
not a passing result. C9 will declare and enforce its chosen deterministic metric,
record an explanatory baseline and rewrite meaningful distractors rather than pad
incorrect choices mechanically. Individual revisions change when meaning/choices
change; bank version and generated reviews update together.

## Dependency contract requests

- A12/A13: stable corrected role/aspect/enumeration/property/CP contracts, catalog
  class coverage and emitted plant examples; C8 snippets must come from real output.
- A15/B12: authoritative elementary/composite library identity, Function-to-block
  references, exported/executed sequence agreement and visible two-block wiring.
- A16: bound rule library, graph patterns, units/conversion and fault injection
  inputs/results before FDD curriculum and quiz keys are rewritten as current behavior.
- A17/B11: actual Brick Point/hasPoint/feed projection and authored class-container
  semantics before container lab and projection claims are taught.
- B13/B14/B16: available symbols, route-edit semantics, clean-profile browser lab
  reproduction and lesson figure rendering/accessibility support.

The current-sheet-only receiver remains untouched. No commits, pushes, deployment
or external participant writes are authorized by this C follow-up batch.

## C7 verification result (2026-12-03)

- `npm --prefix web test`: **33/33 pass**, including content links, public counts,
  revision-aware quiz progress and exact current-sheet-only receiver guards.
- `npm --prefix web run quiz:review:check`: **93/93 artifacts match**; no question
  meaning changed in C7, so bank 5 and individual revisions remain unchanged.
- `git diff --check` passes. No blanket web/Rust/WASM rebuild or browser run was
  performed while A12 was in flight; the changed content is checked independently
  of that pending implementation.
- A `gpt-6-luna` independent reviewer checked each C7 witness, actual Brick feed
  implementation, glossary vocabulary and controller scope; found no factual
  defect and made no edits. This is source QA, not S223 practitioner acceptance.
- Public glossary count updated to 64 to include CXF; all other counts unchanged.
- A12 draft contract reviewed at `contracts/followups-a12.md`: application metadata
  moves to a named graph preserved by TriG. C8 examples/C10 exchange lab must wait
  for the actual generated graph and visible B controls before claiming that flow.
- C8 figure/snippet rendering contract proposed to B: escaped Turtle examples with
  captions/source paths and responsive figures with alt text. No schema/UI support
  is claimed until producer and consumer implementation is verified.

## C8/C9 handoff checkpoint (2026-12-03)

C8 authored/source-verified draft is implemented in `web/src/data/lessons.ts`:
ten lessons, 30 globally unique sections, 87 glossary terms, ten actual-reference
excerpts/figures/worked examples and five supplemental inferred/report/plant
excerpts. `verification/c8-authoring.md` records exact artifact/status/source gates;
`docs/curriculum-review.html` is the concrete reviewer bundle. B approved and
implemented the additive renderer/anchor contract; B owns browser/runtime proof.
Practitioner acceptance and feature-dependent C8 integration remain open.

C9 foundation draft is `web/src/data/questions-foundations.json`, **48 items** for
lessons1–5. Canonical `questions.json` and bank release5 remain unchanged until the
joint freeze. Preserved IDs increment old revisions; new IDs begin at1. Exact
teaching section/source, stable topic and difficulty are authored for every item.
The separate draft deliberately retires process checks and untaught material.

Next bounded lower-cost worker owns `web/src/data/questions-applications.json`:
45 items, nine each for lessons6–10. Read the actual new lesson sections and
`sourceCatalog`, avoid foundation IDs, retain appropriate prior IDs with revision
increments and use new IDs for replacement concepts. Correct positions rotating
0/1/2/3 starting at0 produce joint counts24/23/23/23. Topics are brick, graphics,
fdd, controls, simulation; exact human titles are exported as `quizTopicTitles`.
Do not edit canonical bank, metadata, receiver or lesson data during this split.

`node scripts/quiz-quality.mjs` audits the current canonical bank; after joint
merge use `--check` to enforce authored section/topic/difficulty and both strictly
longest and strictly shortest keyed-choice fractions <=40%. Current old bank has
86/93 strictly-longest keys and remains intentionally failing this future gate.
Foundation draft metrics can be inspected by importing `answerLengthMetrics` from
that module:16/48 longest,19/48 shortest. Applied items should keep each <=40%,
preferably <=35%, with substantive plausible alternatives rather than padding.
Coordinator will merge/factually review, require teaching-section resolution,
advance bank version once and regenerate HTML/CSV reviews together.

Blocked claims to preserve: no current general multi-block user-wired CDL library
until user-owned upstream crates are published/A15verified; no new APAR-library
outcomes until A16contract/runtime; no complete Brick Points/container authoring
claim until A17/B11proof; no automatically achieved regulation until A18actualrun;
no new TriG editable recovery lab until actual B export/import controls exist.

## C9 canonical freeze after coordinator QA (2026-12-03)

The prior split-draft handoff is superseded: canonical bank6 now contains the48+45
repaired questions. Root-authorized capabilities/llms version6 matches content.ts;
counts remain10/87/5/93. Revision baseline/manifest, rich HTML/CSV and teaching map
are current. `verification/c9-coordinator-review.md` records the applied draft's
incorrect-key stage and the independent re-derivation/choice rewrite before merge;
initial worker key-length metrics are explicitly rejected as quality evidence.

Actual final-key metrics are23/93 strictly-longest,36/93 strictly-shortest, with
positions24/23/23/23. All47 unit checks pass. Assembly, quality, question review,
learning review and RDF/term/excerpt source checks pass. No blanket source/Rust/WASM
build ran. Independent all93 review must still examine each actual key text against
its taught section/source in small batches; it is not claimed complete.

C8's rich lesson imports now carry JSON import attributes for Node ESM test discovery
as requested by B. B owns renderer/browser proof and actual new exchange controls.
C10's four new feature labs and independent-person reproduction remain open.

## Independent C9 review resolution and stronger gate

The all93 independent review is complete in `c9-independent-review.json/.md`.
The coordinator resolved the five reported IDs and revised15 items total to
improve neighboring-concept distractors and specificity. Individual revisions,
authored modules, canonical bank6, rich reviews and manifest remain synchronized;
resolution key/section/source evidence is `c9-review-resolutions.json`.

The previous40% all-bank metric is superseded, not accepted as a final guard.
Current shortest24/81eligible (29.6%, p=.2003) and longest23/81eligible (28.4%,
p=.2772) satisfy a35% cap and exact one-sided binomial p>=.01 against.25. Tests
reject real bank5 longest bias, the initial bank6 shortest bias and a sub-cap but
statistically significant synthetic cue; balanced ranks and ties are tested too.
51 unit/source/client tests pass. No Rust/WASM/Vite rebuild occurred in this work.

B records successful C8 renderer/browser evidence:10 actual escaped snippets,
alt-labelled loaded figures, worked reasoning/answers,390px no-overflow, section
links surviving reload and glossary focus. See `b-rich-lesson-browser.log` and
related captures. This does not imply practitioner acceptance or new API lab proof.

## C10 concrete preparation checkpoint

`docs/c10-lab-drafts.md` now specifies the four required flows with actual source
fixtures, proposed/known API/control labels explicitly marked pending, exact
resource/graph/series evidence, independent-person reproduction records, and A13
plant-to-lesson cross-links. It does not publish placeholder lab cards or increase
the learner lab count. Current producer contracts still contain legacy serial-loop
and AHU-owned-observation descriptions; those were reported to A/root for update
rather than copied into new teaching. Actual B11/B12/A16/A14 runtime/UI gates are
required before these drafts become repeatable learner labs. Full C8–C10 scope
remains active, with no practitioner or independent-person acceptance fabricated.

## APAR / staged21C / demo reconciliation checkpoint

All15 C9 resolutions still agree with current taught prose and source-stage backend
contracts; no question meaning/key changed. See c9-contract-reconciliation.md.
Lesson8 now centers the28 APAR research expressions with pinned NIST sources,
mode/time/commissioned prerequisites and a synthetic rule27 persistence example.
API applicability was explicitly raised with A; producer changes remain queued for
native/WASM/browser proof. No fourth serialized fault state is claimed.

Model basis now derives the two-mixed-tank effectiveness ceiling and20.01955C
full-open steady limit, explaining why13C was unreachable and staged21C has
headroom without changing physical sizing. check-coil-reachability.py --check
verifies the analytic record/current request hash; this is not controller runtime
proof. Default duration1800s and target21C are staged; final controller/API/browser
acceptance and snapshot replacement remain open.

B approved `demo` schema for actual Run-only lazy Rust validation. C supplied one
versioned full-model fixture, byte-identical to7866, and metadata in lesson4. The
content test checks fixture identity. B owns demo rendering and runtime verification;
no expected result or fake trace is stored. Plant load actions and new C10 labs
remain draft until the native/UI entrypoints are browser-verified. Practitioner
and independent-person acceptance remain explicitly unevidenced.

Latest C checkpoint checks: focused content/quiz-quality suite9/9, vue-tsc,
93-question assembly/review,10-reference+5-supplement source/term checks, analytic
coil reachability and whitespace checks pass. The broader unit run encountered
the public-schema drift guard during concurrent native schema changes; B was
notified to refresh its owned generated public asset at producer freeze. This is
not recorded as a passing final shared-release suite. No new backend build or
browser execution was performed by C. Full acceptance remains open as above.

## Independent graphics / published CDL checkpoint

Lesson7 now separates authoring geometry from independently RDF-derived generated
P&ID topology/layout/glyphs/routes. The graphic and geometry glossary definitions
and lesson7 worked example agree. `graphic-derived-route` revision3 tests editor
movement invariance; `graphic-route-repair` revision2 is explicitly editor-only.
Bank6 remains unpublished; both authored modules, canonical bank, revision manifest
and human-review HTML/CSV agree. Strong length gate now reports longest22/81eligible
(p=.3670), shortest24/81eligible (p=.2003), both below35% and without p<.01 enrichment.
Source assembly/review/RDF/term/drift/whitespace checks pass. No project compiler,
backend build or browser jobs ran during the urgent actual-WASM fix window.

Published crates.io cdl-model/cdl-cxf/cdl-blocks/cdl-exec0.2.0 checksums and Cargo.lock
resolve the earlier publication blocker. Root-reported native full-registry,
scalar/indexed/whole-array/CXF and writer witnesses are staged evidence, not proof
of the remaining four-sequence physical/external-translation/browser gates. No
upstream repository edits or substitute unpublished dependency were introduced.
The C10 flow notes and accepted CDL source basis are current for that stage.

Full C8/C9/C10 acceptance remains open: graphics System-only/runtime bugs, final
reference/controller freeze, actual labs and practitioner/independent-person
review still require their own evidence. The prior source stages remain historical
in this ledger rather than being silently relabeled as new runtime proof.

## C11/C12 authored checkpoint

See `c12-source-checkpoint.md` for precise changes and source-stage checks.
C11 corrections and C12 depth/excerpt/question/wording changes are implemented;
10 reference excerpts,7 supplements,69 ontology names and10 focused tests pass.
Glossary85/public85; lessons10/labs5/questions93/bank6. Seven question identities
were replaced rather than silently reinterpreted, and38 changed/new items await
independent changed-item QA. Strong length and exact conditional absolute-word
cue guards pass with retained failing baselines. Generated HTML/CSV and curriculum
review match canonical source. Earlier C9 metrics/review above remain historical.

B confirms actual lazy-WASM Lesson4 validation demo proof and existing rich lesson
browser proof. New Brick contextual creation, two-block wiring, APAR injection and
published graph/editable TriG lab reproduction remain open; their source drafts
are not published learner cards. Human practitioner and independent-person
acceptance remain separate outstanding requirements. No final C8–C12 acceptance
or final production corpus/feature claim is made by this checkpoint.

## Independent38-item review resolution

The bounded independent agent reviewed all38 changed/new items against actual
key text, taught sections and source basis (`c12-independent-item-review.*`).
Its initial findings remain preserved. The three coordinator resolutions are
recorded in `c12-review-resolutions.json`: cdl-control-action revision3 narrows
the scenario; simulation-command-headroom revision2 tests command-space limits
and qualifies physical response; semantic-ecosystem-bacnet revision3 uses closer
semantic distractors. Matching lesson10 prose now carries the same qualification.
Canonical modules, revision manifest and review HTML/CSV are regenerated.

Final length gate:23/76 eligible longest (p=.1760),19/78 eligible shortest
(p=.5951), both under35% without p<.01 enrichment. Absolute-word gate passes.
Focused tests10/10, reference/supplement source checks and review drift pass.
This agent review/resolution is not actual practitioner acceptance or independent-
person lab reproduction. C10 coherent UI/browser flows and those human gates
remain open. No compiler/server/browser/receiver operation was performed.

## Shared visual-system migration

Non-editor learning/quiz and generated panels now consume the exact vendored ACE
primitives from the sibling visual system. See `c-visual-system.md` for file scope,
real browser evidence, native radio/multiline exceptions and semantic preservation.
Learning7/7 browser flows, generated/APAR2/2, additional settled light-theme flow,
14 focused units and final shared typecheck pass. Root owns app-wide visual/build
acceptance. C10 runtime lab/human acceptance remains separate; this UI migration
does not silently complete those outstanding requirements.

## C10 actual lab promotion

Five new cards now cover Brick recipe composition, native two-block wiring and
Function/CXF evidence, actual graph-bound synthetic APAR27 healthy/fault/missing
cases, pinned Open223 A-2 readonly generation/preservation, and three plant
examples. This supersedes the earlier source-only/draft status without relabeling
those historical checkpoints. Total labs10; lessons10/glossary85/questions93/bank6
unchanged. Exact resource links use the current model picker/routes and packaged
JSON; original lab labels were aligned with current contained-component and
instructional-rule details controls.

`c10-browser.log` records6/6 current actual Chromium flows in clean contexts,
including resource rendering at390px. S223/Brick/CXF exports are actual downloads;
published source194triples remain isomorphic after TriG export. Synthetic inputs
are separately authored and source-bound, with deterministic fixture drift check.
`c10-content-unit.log` records11/11 focused checks; production web build and
review/assembly/typecheck/whitespace gates pass. See `c10-browser.md` and the
updated concrete review handoff in `docs/c10-lab-drafts.md`.

C10 agent technical reproduction is implemented. Acceptance by a person who did
not write each lab and curriculum review by an S223 practitioner are still absent
evidence, explicitly open. No agent review is substituted for either human role.
Physical fault injection support is a separate B14/A16 producer/UI proof; this
lab uses explicit synthetic evidence and makes no physical-fault claim. Receiver
scopes and bound-workbook behavior remain untouched.
