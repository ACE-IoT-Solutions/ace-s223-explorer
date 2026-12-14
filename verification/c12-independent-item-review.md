# C12 independent changed-item review

Agent review of the 38 items listed in `c9-revisions.json` under `c12Changed`. I checked each current keyed answer against its mapped lesson section and cited source basis, and checked each choice for a second defensible answer. This is source QA only: it is not practitioner acceptance or independent-person reproduction. Full exact item text, source/lesson mapping and per-item judgment are in the JSON ledger.

## Findings

- **Major — `cdl-control-action`:** the stem asks which details matter before execution, but A–C also name details that genuinely matter. Narrow the stem to operating/plant interpretation or make the alternatives explicitly insufficient.
- **Minor — `simulation-command-headroom`:** the key implies physical cooling can always move both ways. Say the *command* has room within configured limits; keep physical response conditional on the declared plant.
- **Distractor quality — `semantic-ecosystem-bacnet`:** the key is correct, but credentials, polling timing and firmware are conspicuously unrelated. Consider closer semantic alternatives.

## Reviewed coverage

- `rdf-type-purpose` — OK; section `lesson-1-rdf-identity`, sources w3c-rdf, pinned-ontology.
- `standard-status-edition` — OK; section `lesson-1-standard-status`, sources open223-status, pinned-ontology.
- `physical-v-semantic` — OK; section `lesson-1-rdf-identity`, sources w3c-shacl, pinned-ontology.
- `semantic-ecosystem-bacnet` — NOTE; section `lesson-1-semantic-ecosystem`, sources bacnet, pinned-ontology.
- `connection-point-medium` — OK; section `lesson-2-medium-paths`, sources s223-interfaces, s223-media.
- `port-owner` — OK; section `lesson-2-interfaces`, sources s223-interfaces, pinned-ontology.
- `media-mixture` — OK; section `lesson-2-medium-paths`, sources s223-media.
- `connected-to-direction` — OK; section `lesson-2-asserted-inferred`, sources s223-path-relations.
- `inference-and-source-graph` — OK; section `lesson-2-asserted-inferred`, sources open223-inference, w3c-rdf.
- `zone-label-class` — OK; section `lesson-3-space-zone`, sources w3c-rdf, s223-zone.
- `template-review-responsibility` — OK; section `lesson-4-authoring-workflow`, sources buildingmotif.
- `semantic-report-separation` — OK; section `lesson-4-shacl-reports`, sources w3c-shacl.
- `inference-rule-scope` — OK; section `lesson-4-shacl-reports`, sources open223-inference, w3c-rdf.
- `measured-property-setpoint-link` — OK; section `lesson-5-property-kinds`, sources pinned-ontology.
- `brick-s223-distinction` — OK; section `lesson-6-brick-alignment`, sources brick-schema, brick-relationships, pinned-ontology.
- `brick-space-deprecation` — OK; section `lesson-6-brick-alignment`, sources brick-pinned, rec-model.
- `brick-alignment-imports` — OK; section `lesson-6-brick-alignment`, sources brick-schema, brick-relationships, pinned-ontology.
- `brick-feeds-direction` — OK; section `lesson-6-points-feeds`, sources brick-schema, brick-relationships, s223-connections.
- `brick-aggregate-flow-export` — OK; section `lesson-6-container-views`, sources portal-model-basis, brick-relationships.
- `graphic-coil-interfaces` — OK; section `lesson-7-route-presentation`, sources s223-interfaces, s223-media, portal-model-basis.
- `graphic-stale-value` — OK; section `lesson-7-value-quality`, sources pinned-ontology, doe-fdd-overview.
- `fdd-topology` — OK; section `lesson-8-rule-patterns`, sources doe-fdd-overview, pinned-ontology, open223-patterns.
- `fdd-pattern-is-query` — OK; section `lesson-8-rule-patterns`, sources w3c-sparql.
- `fdd-apar-mixed-high` — OK; section `lesson-8-rule-patterns`, sources nist-apar-rules.
- `fdd-units` — OK; section `lesson-8-operating-context`, sources qudt-units, nist-apar-operation.
- `fdd-mode-prerequisite` — OK; section `lesson-8-operating-context`, sources nist-apar-operation.
- `fdd-persistence` — OK; section `lesson-8-operating-context`, sources nist-apar-operation.
- `fdd-missing-data` — OK; section `lesson-8-evaluation-evidence`, sources nist-apar-operation.
- `fdd-temperature-difference` — OK; section `lesson-8-operating-context`, sources qudt-units, nist-apar-operation.
- `fdd-explanation-evidence` — OK; section `lesson-8-evaluation-evidence`, sources nist-apar-rules, nist-apar-operation.
- `function-binding-separation` — OK; section `lesson-9-functions-blocks`, sources s223-functions, pinned-ontology.
- `cdl-sequence-evidence` — OK; section `lesson-9-control-execution`, sources cdl-vocabulary, s223-functions, qudt-units.
- `cdl-control-action` — REVISE; section `lesson-9-control-execution`, sources cdl-vocabulary, s223-functions, qudt-units.
- `simulation-unsupported-class` — OK; section `lesson-10-model-boundaries`, sources portal-model-basis, lbl-mixing-volumes, pinned-ontology.
- `simulation-flow-boundary` — OK; section `lesson-10-model-boundaries`, sources portal-model-basis, lbl-mixing-volumes, pinned-ontology.
- `simulation-binding-substitution` — OK; section `lesson-10-feedback-response`, sources portal-model-basis, cdl-vocabulary, pinned-ontology.
- `simulation-energy-sign` — OK; section `lesson-10-interpret-results`, sources lbl-mixing-volumes, portal-model-basis.
- `simulation-command-headroom` — TIGHTEN; section `lesson-10-feedback-response`, sources portal-model-basis, cdl-vocabulary.

Factual checks confirmed the pinned S223 `hasSetpoint`, `connectedTo`, medium and ownership semantics; the Brick 1.5 deprecation/replacement statements; NIST TN1924 Table 2 Rule 27; and the portal’s explicitly bounded simulation claims. No other key/source mismatch or second defensible choice was found in the reviewed set. The APAR items are research/tutorial facts, not Guideline 36 requirements.
