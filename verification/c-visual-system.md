# Learning portal visual-system migration

The non-editor portal uses exact sibling ACE primitives through
`web/src/vendor/ace/index.ts`; root owns the exact-copy manifest, shared CSS and
global cleanup. This checkpoint covers LearnPage, LessonSectionContent,
GlossaryPage, QuizPage, SupportedSubsetPage, LessonValidationDemo and its shared
SemanticReportView child. All authored source files remain below500 lines.

- Shared AceButton replaces lesson selection/completion, hero actions, quiz
  actions, coverage download and real RDF-check/report actions. Variants and
  disabled/loading behavior are explicit; lesson selection exposes aria-current.
- AceField/AceTextInput provide labeled glossary search and quiz email input;
  AceCheckbox preserves the consent meaning and privacy link. The quiz keeps the
  same gate, scoring, revision-safe progress, round history and delivery logic.
- AceBadge renders progress, topic/difficulty and answer/result states. Local
  primitive button/input/badge styles and legacy class collisions are removed.
- The sibling source has no radio primitive. Semantic grouped native radios are
  retained, with token-based focus/status styling and responsive layout. No
  numeric input exists in this bounded scope. AceSearchPanel owns/truncates its
  result set, so glossary uses the shared field/input while retaining the full
  filtering/deep-link behavior.
- Native details/summary, escaped snippets, figures, links, source provenance,
  actual model validation and all content data remain intact.

## Evidence

`c-visual-browser.log`:7/7 actual Chromium flows on the existing5173 preview,
without starting/stopping a server. Covers all10 lessons at390px, completion,
glossary,15-question score/persistence/history, exact source URLs, all snippets/
figures/worked examples, reloadable anchors and actual lazy-WASM validation.
The new shared-control flow checks keyboard consent, disabled gates, real shared
classes, computed primary fill under light/dark themes, answer feedback, selected
lesson, glossary filtering, coverage download and narrow-screen wrapping.
`c-visual-quiz-mobile.png` was visually inspected after the final radio grid fix.
An actual source-link overflow was found and repaired. Tests click the upstream
checkbox's visible label or use focus/Space; no forced input click is used.

`c-visual-unit.log`:14/14 content, quiz-quality, scoring/progress and delivery tests.
Scoped whitespace checks pass. ccc index refreshed with no indexing errors.

Shared typecheck passed immediately after vendor integration; a later producer
edit now blocks it at EditorPage.vue113: missing authoringHost on EditorEntity.
`c-visual-typecheck.log` preserves that current shared error; B/root were notified.
No handwritten contract workaround was introduced. This is a bounded migration
with real browser evidence, not a claim of application-wide visual compliance.
No native build, receiver operation, live submission, commit or deployment occurred.
C10 unfinished control/fault-authoring labs and practitioner/person acceptance
remain separate outstanding scope.

## Generated-panel extension and final gate

At B's request, the bounded migration also covers GeneratedPage and generated/
BrickView, CdlView, FddView, InstructionalRules, SimulationView,
NetworkAssumptionsEditor and NetworkResults. B alone owns GraphicsView's native
renderer and its download control. Source data, equations, bindings and APAR/FDD
execution logic are preserved.

All13 simulation quantities and network numeric overrides use actual AceNumberInput,
with explicit bounds/steps and nullable draft handling. A cleared required quantity
blocks submission instead of coercing it to zero; a finite request is emitted only
after all numeric draft fields are valid. Optional fallback flow retains null.
Network identifier inputs, buttons and checkbox use shared primitives. Real shared
badges express compilation/diagnostic/simulation/FDD applicability and states.
APAR's single-active instance choice uses shared buttons with aria-pressed because
the sibling library has no single-select control. Native JSON textareas remain
multiline within actual AceField: the upstream library has no textarea component.
Their necessary multiline layout/focus uses semantic control tokens; no substitute
single-line or fake shared component is presented.

`c-generated-visual-browser.log`:2/2 actual Chromium flows pass. Existing APAR
coverage plus the new generated shared-control flow exercises real numeric
stepping/arrow editing/blank validation,1800s simulation/property traces, all28 APAR
results with separate applicability/state badges, actual Modelica download,
nullable network fallback and signed override add/remove, and390px layout.
A discovered long-diagnostic flex-row overflow was fixed at its shrinking/wrapping
boundary. `c-generated-light-mobile.png` uses settled light tokens; only sticky
navigation is made static for an unobstructed full-component screenshot.

`c-visual-theme-browser.log`:the additional light/dark keyboard/state/mobile flow
passes after final global cleanup. `c-visual-quiz-light-mobile.png` and
`c-generated-light-mobile.png` were visually inspected, alongside the dark quiz
capture. Shared vue-tsc now passes at the final checkpoint; the earlier missing
DTO error above is historical, not a current unresolved failure. Scoped whitespace
checks pass. Parent owns the integrated production build and final app-wide gate.
No native rebuild/server ownership or receiver/live delivery operation occurred.
