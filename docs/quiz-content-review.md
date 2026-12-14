# Quiz content review notes — bank7

The current release contains93 questions:27 retained IDs have revised wording,
ten repetitive tool/view items are retired and replaced by new Standard223
vocabulary questions, and56 retained items are unchanged. The authored modules,
canonical assembly, public capabilities and review outputs all identify bank7.
Individual revisions invalidate changed-item mastery while retaining old history.

The third-pass additions test conveying Connection classes, the connectedFrom
inverse, connectedThrough versus connectsThrough, constituent quantity basis,
hasAspect/hasSetpoint, hasProperty, quantifiable observable/actuatable classes,
ExternalReference addressing, ofSubstance and difference quantities. Practice
mapped to lessons7/9/10 falls from27 to18; every lesson still has at least six
questions. Section/source mappings are retained for every question.

Current answer-length metrics:20/75 eligible unique-longest keys (exact upper-tail
p=.4125) and23/77 unique-shortest keys (p=.1945). Conditional omission wording is
0keys/1distractor (lower-tail p=.75); display wording is2keys/12distractors
(p=.2364). These checks detect wording associations, not factual or pedagogical
quality. The old omission-cue enrichment remains as a negative regression input.

The exact revisions, retired/replacement IDs, actual metrics and scoped unit
checks are in `verification/c13-third-pass/`. This checkpoint records author
reconciliation and source checks; it does not claim new independent human
acceptance of the questions, curriculum or labs. A fresh independent automated reviewer derived all37 changed/new answers before
reading the keys, then confirmed37/37 matches and52 bounded source checks. Its
`verification/c13-third-pass-independent/result.json` records exact final bank
identity, reasoning, pinned witnesses and the metadata follow-up. This is an
independent agent review, not a human/practitioner credential or lab acceptance.
Earlier bank6 records below retain their original source and reviewer scope.

# Bank6 review history

The canonical `web/src/data/questions.json` contains **93** four-choice questions,
assembled from 48 foundations and 45 applications items. Every item records a
stable ID/revision, key, explanation, source IDs, lesson ID, specific teaching
section, topic and difficulty. The ten topic titles are exported in `content.ts`.

Bank6 follows the standards-centred curriculum rather than the prior tool/process
quiz. Interface classes, media and inference; physical/logical organization; roles,
Domains and Zones; property kinds/aspects; exact observations, actuation and BACnet
references now have direct practice. Brick, graphic, FDD, control and experiment
questions test their taught concepts without claiming pending APIs are available.
Thermal questions cite physical-model sources rather than attributing thermal
behavior to CDL. No licensed-standard clause text or invented S223 term is used.

## Revision and teaching map

`verification/c9-bank5-baseline.json` preserves the previous bank.
`verification/c9-revisions.json` records 33 reused IDs with incremented revisions,
60 new IDs and 60 retired IDs. New IDs began at revision1; the 15 review-driven
choice/prompt changes increment their current revisions again. Changed choices and meanings cannot
reinterpret an old revision-aware attempt as the new question. The bank version is
6 in `content.ts`, public capabilities and the generated review header.

Every question links to an actual globally unique lesson-section ID. The HTML
review links that section in `curriculum-review.html`; the CSV includes bank,
topic, difficulty and section fields. Source and section resolution are checked
separately from factual correctness. A green schema cannot prove the key is true.

## Answer-length audit and factual QA

The bank5 baseline had 86/93 strictly-longest keyed answers and one strictly-shortest
key. Bank6 has **23/93 strictly longest (24.7%)** and **19/93 strictly shortest
(20.4%)**. Keys occupy positions **24/23/23/23**. The strengthened drift gate considers only questions with a unique eligible
extreme: longest23/76 (30.3%, exact upper-tail p=.176), shortest19/78 (24.4%,
p=.595). It requires each fraction <=35% and rejects one-sided exact binomial
p<.01 against a .25 null. Tied extrema are excluded from that denominator. It
reports the complete key-rank histogram and follows actual key text. This is a guard against a simple guessing cue, not proof that all
distractors are pedagogically good.

Coordinator review of the initial applied worker draft found incorrect keys after
choice reordering, weak distractors, an invalid reference to S223 Points, ambiguous
missing-mode logic and a reused-ID revision error. The initial draft's reported
length metrics were computed using those unverified keys and are **not accepted
quality evidence**. The coordinator derived all45 keys again from the taught
concepts, rewrote the alternatives substantively, clarified the mode distinction
and normalized revisions against bank5 before the canonical merge. The final
metrics above use the repaired actual correct answers. See
`verification/c9-coordinator-review.md` for the correction/evidence record.

An independent reviewer checked **all93 items** with actual key text, taught
sections, source basis and distractor contrasts in `verification/c9-independent-review.*`.
The coordinator resolved its five pedagogical/scope flags, revised15 items and
rechecked their concepts against their taught sections. Exact resolutions are in
`verification/c9-review-resolutions.json`. The initial <=40% gate was rejected
because it allowed a new shortest-answer cue; the strengthened test and substantive
alternative revisions replace that intermediate acceptance. Practitioner curriculum acceptance
also remains open; AI review is not recorded as that human acceptance.

## Reproducible checks

- `node scripts/quiz-assemble.mjs --check`: authored modules match the canonical bank.
- `node scripts/quiz-quality.mjs --check`: actual-key length metrics and authored metadata.
- `node scripts/quiz-review.mjs --check`: deterministic answer-key HTML/CSV drift.
- `npm --prefix web test`: source/section links, revision safeguards, bank progression,
  readably acknowledged delivery and current-sheet-only receiver guards.

Review artifacts contain answers and stay outside learner bundles. The optional
receiver remains bound to its workbook with `@OnlyCurrentDoc` and current-only
scope; this content work does not send participant data or change its permissions.

Owner graphics-boundary reconciliation: `graphic-derived-route` is revision3 and
`graphic-route-repair` revision2. The first now explicitly tests that editor-only
moves do not alter an independently RDF-derived generated P&ID; the second
explicitly concerns editor-route geometry. IDs and correct positions are retained,
assembly/reviews are regenerated, and the stronger eligible-extreme gate passes.
No actual browser layout acceptance is implied by these source changes.

## C11/C12 changed-source checkpoint

The second pass replaces seven redundant questions with direct interface-medium,
measured-property/setpoint, coil-interface, APAR27, temperature-difference,
aggregate Brick flow and control-headroom exercises. `verification/c12-replaced-question-ids.json`
records retirement/replacement identity; the revision manifest records all38
changed/new items. Existing changed prompts or choices increment their revisions;
new identities start at revision1. Canonical and authored modules remain93 items.
The all93 independent review above describes the prior checkpoint, not independent
acceptance of these changed items. Independent agent review of all38 changed/new items is recorded in
`verification/c12-independent-item-review.*`; its three findings are resolved in
`verification/c12-review-resolutions.json`. Actual practitioner acceptance and
independent-person lab reproduction remain open.

The absolute-word gate tokenizes whole words (only/every/all/must/any/always/never),
excluding hyphenated technical terms such as read-only. It conditions on the number
of marked alternatives in each question, then computes exact Poisson-binomial
lower/upper tails for marked keys. A one-sided p<.01 fails avoidance or attraction;
questions with no marked choices or all choices marked cannot cue a choice and
are excluded. Current alternatives contain no marked words. Tests retain the
pre-edit bank's distractor cue and synthetic balanced, attraction, avoidance and
hyphenated-term controls. This supplements the length guard; it does not replace
human assessment of plausible distractors or semantic correctness.
