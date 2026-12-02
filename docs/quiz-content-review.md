# Quiz content review notes

The authored bank in `web/src/data/questions.json` contains 93 four-choice items. Each item has an ID, revision, answer index, explanation, source IDs, and lesson IDs. The intended lesson map is RDF, equipment, topology, SHACL, properties, Brick, graphics, FDD, CDL, and simulation for `lesson-1` through `lesson-10`.

Questions are written as learning checks and applied scenarios, not as a licensed-standard clause exam. The bank deliberately avoids made-up clause citations. Open223 is an explanatory resource; its own documentation says its concept descriptions are not definitive and points users to the complete standard. Verify ontology vocabulary against the pinned project snapshot. `s223:Function` is the ontology name; an editor's function-block UI is an application construct and is not an invented `s223:FunctionBlock` term.

Conceptual RDF and SHACL questions are grounded in W3C references. Equipment, ports, media, and ontology behavior cite the agreed Open223 / pinned ontology catalog. Brick questions use Brick's schema documentation for distinctions such as `hasPoint`, `feeds`, `hasPart`, `hasLocation`, `hosts`, and their inverse directions. FDD items cite DOE's AFDD overview for rule/data-driven diagnosis; their particular UI/data-quality scenarios are application-design reasoning. Graphics questions similarly distinguish authored graph semantics from presentation state and are application-design checks, not ontology requirements. CDL/simulation questions are checked against the implemented supported scope: conservative finite-volume air and water states for the reference AHU and one closed chilled-water circuit, with signed shared coil heat, prescribed zone return and ideal reservoir boundaries. The coil conductance ratio is UA/Cmin, not effectiveness. Branching networks and multiple circuits remain unsupported.

Capabilities must be stated precisely. The portal now runs pinned production SHACL/AF validation and inference. The complete, applicable, and conforms fields have distinct meanings; conformance reflects all report severities, while generation usability is a separate policy. Validation does not verify a physical installation. Arbitrary RDF remains read-only, generated Brick output can have mapping limits, and the simulator rejects unsupported branching topologies. Questions about boundaries should reflect the current implementation.

Run `node scripts/quiz-review.mjs` to produce the human-review HTML and spreadsheet-friendly CSV. Review output contains correct answers and must stay out of learner-facing bundles. Run the same command with `--check` to verify generated files have no drift. Increment a question's revision when its meaning or correct answer changes. Review lesson and source IDs against the coordinator's catalogs before publishing.

The optional Apps Script receiver is a separate deployment. It records consent-bearing round results in a bound Sheet, deduplicates by session ID, and acknowledges receipt. It does not contact CRM services or independently calculate the score. See `integrations/google-apps-script/README.md` for the operator setup required before enabling a results endpoint.

## Final review revision notes

Reviewed 2026-12-02 against the current semantic contracts, A4 production verification, B2 portal handoff, control/simulation contracts, and primary source catalog. Revisions 2: `validation-output-user` now tests exact SHACL severity and the separate usability policy; `planned-capability-language` now tests the current production validation profile; `planned-simulation-label` now tests the unsupported branching diagnostic. Added six applied questions on applicability, severity, UA/Cmin, explicit energy boundaries, signed heat transfer, and finite-volume storage. The bank now has 93 items, at least six mapped to each of the ten lessons.

This is bank release 2. Application-specific questions also link the packaged
`portal-model-basis` page so exact solver equations and report policy are not
incorrectly attributed to general LBNL or W3C background documents. The bank's
source and lesson references, balanced positions, and revision-aware progression
are checked separately from factual review.

Remaining limitation: the solver supports the reference single air path and one closed water circuit, not split/merge or branched networks. Its thermal model is educational and does not establish design-grade prediction or installed-system commissioning.
