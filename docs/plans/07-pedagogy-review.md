# Pedagogy review: completeness, salience and teaching

Review date: 2026-12-20. This review reads the code and content only; nobody walked the app in a
browser.

## The yardstick

Learners should leave understanding that **one S223 model drives HMI, Brick, analytics,
simulation and control, and each layer adds only a little context**. They should also be able to
trace one entity under one identity through every layer. Every finding below is judged against
that goal.

Summary: the content is complete and accurate, and the course is built around this goal. Three
things work against it:

- There is no single model to follow.
- The Workspace doesn't show a change spreading across the layers.
- The quiz barely tests the goal.

The problems are in salience and connection between parts, not in missing material.

## What works (keep)

- **Lesson order tells the story.** Modeling comes first (lessons 1–5), then the five uses
  (6–10). The course ends with "Change one triple, watch the layers".
- **Every layer lesson opens the same way.** It states what the layer uses from the model and
  what you add.
- **The lessons target real misconceptions:**
  - a label versus an identity
  - `contains` versus `hasMember`
  - a command versus proof it happened
  - a drawing versus the modeled connections
- **Live demos** cover inference, SHACL validation and regenerating the layers.
- **Five labs contrast a model edit with a layer-settings edit.** This is the right design for the
  goal: `lab-move-supply-observation`, `lab-remove-setpoint-link`, `lab-change-control-context`,
  `lab-change-simulation-context` and `lab-generated-control-coverage`.
- **Selection carries across layers.** The selection is global, it survives a layer switch, and
  it highlights matches in both panes. "Where is this used" works.

## Findings, highest impact first

### 1. Learners are sent to three different models

- The landing page says "Follow one supply-air temperature Property through every use".
- Its buttons and the `ModelWorkflow` diagram open `guideline36-two-zone`
  (`web/src/components/LearnPage.vue:46`, `web/src/data/layer-learning.ts:10`). That model is
  also the Workspace default (`web/src/lib/project.ts`).
- The lessons, the reads/adds table, "One sensor, five uses", the closing demo and the layer labs
  all use `apar-instrumented-ahu` (`web/src/data/layer-learning-evidence.json`,
  `web/src/components/OneSensorTrace.vue:3`, `web/src/data/labs-layers.ts:2`).
- The older labs in `labs-v2.json` open `reference` (Single duct VAV).

A learner told to follow `urn:pid:apar-instrumented-ahu:entity:supply-temp` lands on a model
where that IRI doesn't exist. The UI admits the gap: `LayerReadsAdds.vue` says "the recognised
two-zone example has different counts".

**Fix (C18.1):** use one running model everywhere: the landing page, the diagram, the Workspace
default, the lessons and the labs. Either move the lessons to the two-zone model, or make the
instrumented AHU a recognised Guideline 36 configuration so it can be the default.

**Done when:** every learning link opens the same example, and the lessons' Property IRI exists
in the default Workspace model.

### 2. Change badges appear only on the active layer (B25 regression)

- After an edit, `web/src/lib/use-live-workspace.ts:34` regenerates only
  `generateArtifacts(activeLayer.value)`. The other layers stay `pending`.
- `recordLayerChanges` (`web/src/lib/layers.ts:33-46`) skips pending layers, then runs
  `previous=next`. That throws away the "before" values of every layer it didn't regenerate.

As a result, Brick, Simulation and Control never show a change badge, even after the learner
opens them. In those layers "Where is this used" shows "Not evaluated yet". The badge text is
often the generic "Model facts or layer context changed", and the badge clears when the learner
clicks the tab. B25 is ticked done, but the badge item doesn't work for any layer that isn't open.

**Fix:**

- After an edit, compute lightweight manifests for every layer in the background. At minimum,
  keep the last values of pending layers as their baseline.
- Show an "This edit affected N layers" summary that stays until the learner dismisses it.
- Make badge text specific.

**Done when:** editing the model from HMI produces correct badges on Brick, Simulation and
Control without opening them.

### 3. "You add" doesn't look small (A34, B29.1)

- `LayerHeader.vue:27-28` shows "Uses from the model: N resources / Supplied context: N records".
  The supplied-context count includes defaults and implementation details.
- Captured counts for added context:

  | Layer | Context records added |
  |---|---|
  | HMI | 0 |
  | Brick | 0 |
  | Analytics | 38 (against 14 read from the model) |
  | Simulation | 16 |
  | Control | 27 |

  These numbers contradict "only a little context".
- The tab order (`layers.ts:5`) suggests added context grows from left to right, but Analytics
  adds the most.
- RDF reads 228 items and adds nothing, so presenting it as a "layer" is confusing.

**Fix:**

- Count only values a designer enters under "You add". Put defaults and internals in a collapsed
  list.
- Restore the planned "Reads / You add" wording.
- Treat RDF as a view of the model, not a layer.

### 4. The modeling lessons (2–5) never say which layer needs each fact

- Lessons 2 and 3 never name a layer. The reason each fact matters is left until lessons 6–10.
- Several paragraphs explain shape-rule internals:
  - `EquipmentShape` medium propagation
  - `SensorShape` unique-owner inference
  - `HeatTransferRoleShape`
  - `isDeltaQuantity`

  For an introduction built around the goal, that is reference material.

**Fix:**

- End each modeling concept with one line on who reads it. Example: "Without `mapsTo`, the HMI
  sensor leader and the Brick aggregate feeds path both break."
- Move shape-rule detail into collapsed "Deeper: what the shapes do" asides.

### 5. The quiz barely tests the goal

Questions in this section are drawn from `questions.json`, built from
`questions-foundations.json` and `questions-applications.json`.

- **Only 6 of 101 questions test the goal.** They are the `layers` topic:
  - `shared-property-five-uses`
  - `control-context-versus-model`
  - `observation-move-shared-effects`
  - `setpoint-link-cross-layer`
  - `layer-additional-context`
  - `same-property-label-change`

  All six are tagged "applied". None is foundation or analysis.
- **About 29 questions test trivia:** exact predicate or class names, versions, or how the portal
  is built. Examples: `connection-point-medium`, `cnx-inference-purpose`,
  `brick-space-deprecation`, `differential-sensor-reference`, `brick-aggregate-flow-export`.
- **Lesson 1 ("One model, many uses"):** only 1 of its 9 questions tests the goal.
- **The layer lessons are tested least.** Questions per lesson (foundation/applied/analysis):

  | Lesson | Questions (F/A/An) |
  |---|---|
  | 1 | 9 (3/4/2) |
  | 2 | 15 (5/8/2) |
  | 3 | 10 (2/4/4) |
  | 4 | 9 (4/3/2) |
  | 5 | 17 (4/8/5) |
  | 6 | 9 (3/4/2) |
  | 7 (HMI) | 6 (0/4/2) |
  | 8 | 9 (3/4/2) |
  | 9 | 11 (3/6/2) |
  | 10 (Simulation) | 7 (2/3/2) |

- **Wording gives answers away.**
  - Wrong choices use "because…", "proof", "automatic", "regardless" or "every", while the
    correct choice doesn't. This happens in 9 questions: `port-owner`,
    `shacl-report-severities`, `bacnet-property-reference`, `fdd-mode-prerequisite`,
    `simulation-binding-substitution`, `control-context-versus-model`,
    `observation-move-shared-effects`, `same-property-label-change`,
    `generated-control-recognition`. Four of the nine are questions on the goal.
  - In `brick-alignment-imports`, `simulation-flow-boundary`, `simulation-achievable-target` and
    `cdl-signal-units`, the correct answer is the short, hedged one.
  - In `setpoint-link-cross-layer`, `model-review-order` and
    `quantifiable-observable-actuatable`, the correct answer is noticeably longer than the rest.
- **Other quality issues:**
  - `observation-move-shared-effects` asks what to *inspect*, but three of its choices are
    instructions.
  - `fdd-temperature-difference` (a calculation) and `simulation-binding-substitution`
    (reasoning) are tagged foundation.
  - `semantic-ecosystem-haystack`, `standard-status-edition`, `cxf-exchange` and
    `fdd-apar-mixed-high` test recall of the lesson's wording.

**Fix:**

- Add about 10 cross-layer questions that ask "given this model change, which layers change and
  which don't?". Cover foundation and analysis difficulty as well as applied.
- Move about 10 trivia items out of the scored bank.
- Even out choice length and absolute wording in the questions listed above.

### 6. The labs never ask for a prediction

- The five change-the-model labs ask learners to "compare coverage" or "explain", but never say
  what should happen.
- `lab-apar-evidence` is the model to copy: a 32 °C bound, a fault after 180 s, and an "unknown"
  result when the data is empty.
- `lab-follow-generated-views` is the central trace-one-identity lab, but it has no change step.
- `lab-read-shacl-report` says "after repairing a finding" without saying which finding.
- The final step of `lab-run-reference-simulation` asks for desired-versus-measured curves.
  Step 3 of the same lab says those curves may not exist for this network.

**Fix:**

- Add a "predict which layers change" step before each edit.
- State the expected result for each layer after the edit. Example: "Analytics loses the
  supply-temperature binding; HMI still shows the value."

### 7. The closing demo shows only half the contrast

`LessonLayerDemo.vue` moves the observation location (a model edit) and lists coverage counts
per layer. The other half is changing only a PI gain: the model stays identical, but the response
changes. That half exists only in the prose and the labs.

**Fix:** show both edits side by side in the same widget, with the affected layers visible
rather than only coverage numbers.

### 8. Internal project process shows up in learner text

- **Lesson 8:** "Agent source review is recorded separately from the outstanding human comparison
  with the published Addendum."
- **Lesson 6:** "These two projections are portal policy".
- **"Basis & sources" on all 10 lessons:** "at commit 0c5d50bf…; pinned file and checksum are
  recorded in this repository".
- **Lessons 9 and 10:** mention Cargo.lock and "publication is separate from complete portal
  execution/translation acceptance".
- **"pinned":** 16 times in the lessons, 7 quiz prompts, 7 glossary definitions, and several labs.
- **Labs:**
  - `lab-follow-generated-views`: "supported subset or educational artifact"
  - `lab-run-reference-simulation`: "Rust physical solver"
  - `lab-published-generation`: "does not establish … conformance of this portal"
- **Learn page:** "Existing lesson bookmarks and completion records keep their identities as the
  learning path evolves."

**Fix:** keep provenance in `verification/`. Learner text should name the source and edition
only.

## Smaller items

- **Lesson 1 opening order.** It states the goal before defining Standard 223, and the
  edition/namespace paragraph sits in the opening section. Lead with the `AHU1_SAT` problem, then
  the goal, then the running example.
- **Prose density.** Lessons run 800–1,200 words in 13–19 paragraphs. "not" appears 61 times
  across them, and many paragraphs end with a disclaimer. Each statement is correct, but the
  warnings bury the positive claim. Add a 3-bullet takeaway at the end of each lesson.
- **Worked examples show the answer at once.** Put the answer behind "Show answer" so learners
  try first.
- **Glossary gaps:**
  - No entries for *layer*, *binding*, *Point*, *observation location*, *HMI*, *APAR*, *Guideline
    36*, *named graph* or *Turtle/TriG*. *Layer* and *binding* are the goal's own vocabulary.
  - Circular definitions: `brick-relationship`, `observable-property`, `brick-class`, `cnx`.
- **Deep links don't select anything.** `App.vue` reads only `?layer=`. Add `?select=<iri>` so
  lesson links preselect the supply-air temperature Property.
- **No route back.** Add a "Back to lesson N / lab step k" chip when the Workspace is opened from a
  lesson.
- **Opening an example replaces work.** It replaces an edited project without warning; ask first.
- **Narrow screens (B29.4).** Below 1200 px the model and layer panes are never visible together.
  Keep both panes at 1024 px or wider.
- **Forward reference.** The Simulation lesson (displayed 9th) uses `Controller executes Function`
  and `hasInput`/`hasOutput` before the Control lesson (10th) teaches them. Add a one-line
  preview, or teach Function in lesson 5.
- **Stale outline.** `docs/curriculum-layer-outline.md` says the closing lesson changes "one
  actual label triple"; the demo changes `hasObservationLocation`. It also says "Quiz bank 9",
  while the code says version 10.

## Plan status

The ticks on A30, B23–B26 and C15 overstate progress. The open packages are the ones that carry
the goal:

| Package | Ticked | Still open |
|---|---|---|
| B25 | 6/6 | Change badges don't reach layers that aren't open (finding 2) |
| B26 | 7/7 | One default model only half met (finding 1) |
| A34 | 0/12 | Honest manifest and coverage counts |
| B29 | 0/11 | Reads/adds wording, legibility, narrow layout |
| C18 | 0/7 | Single running model, labs, stale text |

## Suggested order of work

1. Use one running model everywhere (C18.1).
2. Fix change badges so every layer shows them, and add the "this edit affected N layers"
   summary.
3. Make "You add" honest: designer-entered values only (A34, B29.1).
4. Add "who reads this" lines to lessons 2–5 and move shape-rule detail into asides.
5. Add predict-then-observe quiz questions and expected per-layer lab results; cut trivia from
   the scored bank.
6. Remove internal process wording from learner text.
7. Smaller items as capacity allows.

## Implementation pass — 2026-12-20

The original findings above describe the reviewed baseline. This pass implements
the following changes; the executed checks and their limits are retained in
[`verification/pedagogy-review-2026-12-20/`](../../verification/pedagogy-review-2026-12-20/).

| Finding | Implemented change | Acceptance boundary |
|---|---|---|
| 1 — running model | Core lessons, trace, experiments and ten core labs use `guideline36-two-zone` and its actual `supply-temp` Property. Lesson links select that IRI. Source-exact RDF excerpts and the simulation request are regenerated from that example. | Five optional comparison labs deliberately retain their named alternative examples and are labeled separately. |
| 2 — change badges | Idle native summaries evaluate unopened consumers; completed baselines survive pending updates, including an edit before the first summary. Output fingerprints detect changes with unchanged counts. Descriptive badges and an affected-use count persist across tab navigation until dismissed or replaced by another edit. | Summaries avoid transporting rendered artifacts but still compute native projections. This is not a new speed acceptance claim. |
| 3 — additional inputs | Headers show Reads / You add, explain supplied settings separately, and collapse defaults and implementation inventories. RDF is the model view, outside the five-use count. | No invented count of designer-entered values; input provenance remains visible. This does not close every A34/B29 item. |
| 4 — modeling lessons | All twelve sections in lessons 2–5 name their consumers. Shape-rule internals move into deeper asides; all ten lessons end with three takeaways. | Editorial implementation; a human novice comprehension review remains outstanding. |
| 5 — quiz | Bank 11 retains 101 scored items: ten new cross-layer questions span foundation, applied and analysis; ten reference questions move to an unscored file; sixteen named choice sets are revised and two difficulty tags corrected. | Assembly, revision and cue checks run; human pedagogical acceptance remains outstanding. The archive is not presented as scored practice. |
| 6 — labs | Core exercises ask for predictions and concrete comparisons. The trace lab includes a rename, SHACL names a missing observation location to repair, and simulation requests a desired trace only when present. | Automated workflows cover representative edits; every lab still needs an independent practitioner walkthrough. |
| 7 — closing contrast | One observation-location statement and one S231 PI parameter can each be changed independently, with both completed five-use comparisons retained side by side. The PI experiment executes actual native simulations with the same inputs. | This proves functional behavior for the captured input, not independent physical accuracy. S223 building facts stay fixed during the PI edit; the S231 parameter statement changes. |
| 8 — learner copy | Source/edition language replaces internal review, commit and dependency-lock prose in the lessons; provenance remains in the evidence captures. | Technical limits needed to interpret a result remain visible. |

Smaller changes include hidden worked answers, nine glossary entries and four
revised definitions, a Functions preview before Control, internal return links,
confirmation before replacing saved work, both workspace panes at 1024 pixels,
and the corrected closing-experiment/bank outline. See
[`docs/workspace-learning.md`](../workspace-learning.md) for the link and summary
contract and [`docs/browser-acceptance.md`](../browser-acceptance.md) for test scope.

The final Validation page packages only the selected learning-workflow receipt.
It keeps local functional checks separate from human learning outcomes,
independent physical validation and hosted-release verification. The existing
physics receipts and their capture dates are not recertified by this pass.

This implementation does not blanket-close A30, A34, B23–B29, C15 or C18. Their
unrelated requirements, human reviews and performance targets remain governed by
their own plans.

Executed local acceptance: 600 Rust tests pass (nine manual checks remain
ignored), 73 frontend tests pass, and the four native workspace tests pass.
The full development browser matrix passes 56 cases with one isolated receiver
fixture skipped; the selected production-base-path matrix passes all 20 cases.
Two final lesson-copy checks and three post-packaging Validation checks on each
URL form also pass. Quiz assembly/review/cue checks, the production build, source
capture checks and all 13 packaging guards pass. The normal root preview is
restored at `http://127.0.0.1:4191/`. These results are local to the captured
sources and binaries; no new hosted-release verification is claimed.

## Follow-up review — 2026-12-21

This review checks the implementation pass against the code, not against the table above.

**Re-run here:** `npm test` (73 of 73 pass), `npm run quiz:review:check` and `npm run build`
all pass.

**Not re-run here:** the Rust suite, the Playwright browser matrices and the native workspace
tests. Their results are as reported above. Nobody has walked the app in a browser.

### Verified as fixed

| Finding | Evidence |
|---|---|
| 1 — running model | Every core learning link opens `guideline36-two-zone`: 13 links, including the landing page, trace, demo and core labs. That model is the Workspace default (`web/src/lib/project.ts:5`). `urn:pid:guideline36-two-zone:entity:supply-temp` exists in it. `App.vue` honours `?select=`. Only the optional comparison labs (`labs-v2.json`, `labs-followups.ts`) open other examples. |
| 2 — change badges | `web/src/lib/use-live-workspace.ts` summarizes all layers in the background with `readWorkspaceManifests` once the editor is idle. It keeps a baseline across project revisions, and `recordLayerChanges` is no longer called from the active-layer-only path. |
| 4 — modeling lessons | All 12 sections in lessons 2–5 end with a "Who reads this" line and carry a `deeper` aside. All 10 lessons have three `takeaways`, and lessons are about 100–250 words shorter. |
| 5 — quiz | 101 scored items. The `layers` topic went from 6 items (all applied) to 16 (3 foundation, 9 applied, 4 analysis). |
| 8 — learner copy | No commit hashes, `Cargo.lock`, "portal policy", agent/human-review prose or "Rust physical solver" remain in learner text. "pinned" now appears only in `questions.json` `sourceIds` (63), which the UI doesn't render. |
| 6, 7 — labs, demo | The lab data contains prediction steps. The demo code was reviewed but not run in a browser. |

### Still open: for the dev team

1. **"You add" no longer misleads, but it doesn't show the point either (finding 3, A34/B29.1).**
   `LayerHeader.vue` now shows "You add: review settings" with the defaults collapsed. That
   removes the false count, but "only a little context" is now just asserted. The captured
   evidence still reads:
   - Analytics: 38 added against 19 read
   - Simulation: 15 added against 72 read

   **Do:** add designer-entered inputs as their own category in the native manifest: values a
   designer must supply, separate from defaults and implementation detail. Show that count beside
   Reads, for example "Reads 72 · You add 3".

   **Done when:** every layer header shows a small, source-backed count of designer-entered
   inputs next to its read count, and the lesson table uses the same numbers.

2. **The default model opens with unmet requirements.** `layer-learning-evidence.json` shows Brick
   at 269/276 and Simulation at 70/73 on the running example.

   **Do:** either satisfy these in the example, or name the missing items in the Brick and
   Simulation lessons as an intended exercise.

   **Done when:** a first-time learner sees either full coverage, or missing items the lessons
   explain.

3. **No human acceptance yet.**

   **Do:**
   - Run one novice comprehension session on lessons 1–5 with the new "Who reads this" lines and
     takeaways. Ask the learner to state, in their own words, what each layer reads and adds.
   - Have one practitioner walk the core labs end to end, comparing each written prediction with
     what the app actually shows.

   **Done when:** the findings are recorded in `verification/pedagogy-review-2026-12-20/` and any
   lab whose prediction doesn't match the app is fixed.

4. **Re-run the suites this review skipped.** Run the Rust suite, the native workspace tests and
   both Playwright matrices on the branch from item 5. Include the background-summary path:
   - Edit on HMI and confirm that Brick, Simulation and Control get badges without being opened.
   - Edit again within 1.5 s and confirm there are no stale or duplicate badges.

5. **Repository hygiene.**
   - This pass is uncommitted on `main` and mixed with earlier unrelated changes. Move it to a
     feature branch, for example `feature/pedagogy-review-pass`, and squash-merge it through a PR.
   - Add this file to `docs/plans/README.md`.

### Smaller items not yet checked

These were reported as done above but weren't verified in this review:

- hidden worked answers
- the glossary additions
- the Functions preview before Control
- the return links
- the replace-project confirmation
- the 1024 px two-pane layout

Confirm them in the browser walkthrough (item 3).

### Implementation follow-up — December 21, 2026

- Headers and the generated lesson inventory now use the same native
  `designerInputs` category. It counts required designer values beyond model facts
  and supplied defaults, rather than every editable field. The running example
  reports HMI 0, Brick 0, Analytics 1, Simulation 0, Control 0 and Guideline 36 0.
  Adding the missing cooling changeover threshold to the model removes the
  Analytics requirement; an entered layer override supplies it without becoming
  a model fact.
- The two-zone simulation now receives its own supplied boundary assumptions
  (72/72 coverage). Lesson 6 explicitly explains the seven remaining aggregate
  Brick feed warnings (269/276); these are separate from designer input counts.
- Actual native SHACL findings carry a deterministic source label and existence
  flag. Focus navigates to the submitted resource even without generated views.
- A new browser check commits two edits within 1.5 seconds and checks one current
  background summary and persistent unopened-layer badges. See the new dated
  evidence bundle for the final broader matrix results.
- Work is isolated on `feature/communications-rust-review`, based on the prior
  release candidate. The original implementation was on a pedagogy feature
  branch rather than `main`; the earlier review's branch observation was stale.
- Human sessions remain **pending**. The explicit
  [novice/practitioner protocol](../../verification/pedagogy-review-2026-12-20/human-acceptance-pending.md)
  records the tasks and evidence needed. Automated browser acceptance does not
  establish comprehension or independent practitioner reproduction.

The complete follow-up matrices now pass 59 cases in development and 59 under
`/ace-s223-explorer/`, with one configured-receiver fixture case skipped in each.
Native checks pass 606 tests (nine manual checks ignored), frontend checks pass
73, and the new rapid-edit/source-focus scenarios pass. Actual receipt paths and
limits are in the new dated bundle. Human sessions remain pending.
