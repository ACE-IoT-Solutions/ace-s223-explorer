# Semantic validation profile

The production engine loads the pinned [223 ontology](../ontology/223p.ttl) and every
document in the offline [import manifest](../ontology/imports/manifest.json). Runtime
validation never fetches imports from the network. The reviewed Shifty 0.5.1/Oxigraph
compatibility port preserves Rust 1.85; provenance, original licenses and the
compatibility patch accompany the vendored sources.

The input is a default RDF graph. Ontology and imported shape statements remain
readable during rules and nested constraints. Shape targets select model data under
the engine's `Union` mode; the portal does not validate the ontology's own metadata as
if it were user equipment. All official and imported shapes remain available. This
is the model-entry profile verified against the independent reference tools; it is
not a universal SHACL implementation certification.

`SemanticReport` is generated in [semantic-generated.ts](semantic-generated.ts):

- `conforms` is the engine's exact all-severity report result. Warning and info
  findings remain present. Generation may use a completed applicable graph without
  violations; this separate usability policy never rewrites the SHACL report.
- `complete` records whether evaluation completed. Parse, unsupported-feature,
  inference-limit and engine failures produce structured diagnostics and no complete
  semantic report. They do not become empty conformant results.
- `applicable` identifies an S223 model suitable for this editor's profile. It is
  independent of conformance; an arbitrary graph with no applicable S223 model is
  preserved without being presented as a validated building model.
- `assertedTurtle`, `inferredTurtle` and `modelTurtle` distinguish input, rule delta
  and their union. None includes the ontology/import dataset. `reportTurtle`
  preserves complete report RDF, including complex path descriptions.

The RDF facade preserves datasets through TriG/JSON-LD. Turtle serializes the default
graph. Semantic evaluation explicitly rejects named-graph datasets instead of
silently dropping statements. The CLI also rejects JSON-LD-to-Turtle conversions
that would lose named statements. Each input document has its own blank-node scope.

Inference has explicit pass and inferred-triple limits. Exhaustion is an error,
never a conformant truncated closure. Shapes are prepared once and cached; each
validation starts an independent model session. Reports identify the focus, path,
value, constraint component and severity. Project diagnostics additionally map
resources to local editor IDs; connection-point findings focus their equipment.

Passing these checks establishes results under the declared pinned shape profile.
It does not verify an installed building, commission controls, or establish a
simulation's physical fidelity.

The release's isolated Equipment/Preset/Actuator creation checks exercise drafts.
They preserve the official all-severity `conforms` result, require exact complete
native/external findings and reject structural Violations. Open-port Info and
unobserved-point Warning findings remain explicit in their receipts; they are
not described as conformant completed models. A missing-medium negative must
produce an actual Violation. Composite checks also compare complete inferred
graphs and reject missing children, roles and commands. The separate completed
example and contextual-sensor gates still require zero findings.
