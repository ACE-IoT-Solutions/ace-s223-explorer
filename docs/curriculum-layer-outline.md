# One model, many layers: curriculum outline

The fifth-pass learning path starts with one S223 model and follows its reuse in
HMI, Brick, analytics, simulation and control. Each consumer reads shared model
facts and adds task-specific context. The running specimen is
`examples/guideline36-two-zone.json`; source-exact excerpts and actual native
layer/simulation witnesses are recorded in
`verification/fifth-pass/learning/source.json`.

| Display order | Stable lesson ID | Subject |
| --- | --- | --- |
| 1 | `lesson-1` | One model, many uses; flat point names versus explicit observation paths |
| 2 | `lesson-2` | Things, interfaces, media and inferred connections |
| 3 | `lesson-3` | Assemblies, Systems, spaces and service domains |
| 4 | `lesson-5` | Properties, observations, setpoints and actuation |
| 5 | `lesson-4` | Authoring, model checks, inference and exchange |
| 6 | `lesson-7` | HMI: uses the model; needs no new inputs for the spatial layout |
| 7 | `lesson-6` | Brick: shared source identities and optional presentation groups |
| 8 | `lesson-8` | Analytics: matched graph signals plus operating and time context |
| 9 | `lesson-10` | Simulation: model topology plus physical assumptions |
| 10 | `lesson-9` | Control: recognised equipment and points plus designer values; authored alternatives |

Stable IDs keep their existing subjects. Every previous section ID keeps its
original owner. Existing `#learn/lesson-N/section-id` URLs, quiz `lessonIds` and
`sectionIds`, and `ace-s223-progress-v1` completion entries remain valid. Display
order changes; no saved completion is reassigned to another subject.

The opening model-use and settings table and “one sensor, five uses” trace share the exact
Supply air temperature Property IRI. The closing lesson changes one actual label
triple and regenerates layer lineage. Modeling lessons run real WASM inference
and switch between actual asserted and inferred statements in place. These
interactions preserve the editor document.

New labs distinguish model edits from layer-context edits: move the supply
observation, remove `hasSetpoint`, change one PI parameter, change one physical
assumption, and remove a required observation to inspect generated-control
coverage. Lab resources link directly to the model and intended workspace layer.

The Guideline 36 lesson identifies the actual open Buildings 15.0.0 source pin,
imported class scope and class-specific edition evidence. The reheat Controller
cites the May 2020 guideline; the selected AHU classes use the general Guideline
36 designation. Source import, executable runtime coverage, reference comparisons
and full-edition conformance are distinct claims; Control exposes the supported
scope and its evidence. Authored CDL remains the path for other configurations.

Quiz bank 11 includes 101 revisioned questions, with eight cross-layer/generated
control items and a corrected published-standard question. Lesson/topic filters
are intersected before sampling. Browser-only practice starts without collecting
email or consent; a configured remote receiver retains the email/consent gate.

This is a concrete implementation/review outline. It records neither S223
practitioner acceptance nor independent-person lab reproduction. Use the rendered
`curriculum-review.html`, current source captures and actual browser receipts for
review; automated source checks do not replace those human acceptance gates.
