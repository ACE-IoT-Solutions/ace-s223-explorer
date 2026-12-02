# Generated artifact contracts

All artifacts derive from the compiled RDF graph. `ProjectDocument` contributes user labels and
layout/route presentation hints only. Diagnostics use `pid_model::Diagnostic` (`code`, lowercase
`severity`, `message`, `targets`). JSON structs derive serde and TS-RS; generated arrays are stable.

## Brick projection (`brick-view`)

`generate(graph: &s223_rdf::Graph, project: &pid_model::ProjectDocument) -> Result<BrickArtifact, Vec<Diagnostic>>`.
`BrickArtifact` contains `sourceOntology`, `sourceVersion`, `entities` (each has `sourceId`,
namespace-neutral `classIri`, `label`), `containers` (mapped parent entities with member IDs), `relationships`
(`sourceId`, verified Brick `predicateIri`, `targetId`, and graph `sourceIds`) and diagnostics for
unsupported source classes. Official S223 `contains` yields Brick `hasPart`; `encloses` yields REC
`includes` as a presentation approximation. Connection direction and child-port `mapsTo` produce
Brick `feeds` with source connection and port
IRIs retained as evidence. Ontology source is the
official Brick 1.5.0 release pinned with checksum in `ontology/brick/README.md`. This is a presentation
projection, not a conformance assertion. Brick equipment targets are heuristic categories. A generic
`SingleDuctTerminal` maps to `brick:Terminal_Unit`; only the graph's explicit application
`equipmentTemplate "vav-terminal"` refines it to `brick:VAV`. `PhysicalSpace` maps to the generic
`rec:Space` replacement identified by Brick 1.5.0's deprecation metadata. A `DomainSpace` maps to
`rec:HVACZone` only when its graph `hasDomain` is `s223:Domain-HVAC`; otherwise it is unsupported.
These REC targets use exact IRIs (`https://w3id.org/rec#Space` and `#HVACZone`) named by the pinned
Brick source; this does not assert an S223/REC class equivalence. S223 `contains` projects to
`brick:hasPart`; `encloses` projects to `rec:includes` as a spatial inclusion presentation, not a
formal predicate alignment. Brick feed relationships are emitted when both endpoint owners map to
classes. Unsupported `Junction`s retain an `UnsupportedBrickMapping` diagnostic, and flows through
them are omitted rather than inferred transitively. Source-term presence tests do not establish
class equivalence or ontology conformance.

## Graphics (`s223-graphics`)

`generate(graph, project) -> Result<Scene, Vec<Diagnostic>>`. `Scene` contains `width`, `height`,
`symbols` (`id`, S223 `kind`, `label`, `x`, `y`), `lines` (`id`, `from`, `to`, `path` points),
`bindings` (`propertyId`, `symbolId`, `label`, `unitIri`) and diagnostics. Property ownership bindings and graph `TemperatureSensor observes` bindings both render, so a sensor symbol can bind an observed property owned by its AHU without inventing a Sensor `hasProperty` triple. Graph RDF types determine equipment, Junction and DomainSpace symbols. Asserted connections resolve endpoint equipment through child-port `mapsTo` chains; graph QUDT assertions provide units. Project geometry supplies presentation hints.
`to_svg` serializes a scene with escaped XML text/attributes.

## Fault detection (`s223-fdd`)

`generate(graph, project) -> Result<RuleSet, Vec<Diagnostic>>` selects graph-matched educational templates and reports unmet prerequisites in `RuleSet.diagnostics`. Current low-supply-air-temperature template requires a coil contained in an AHU, a graph connection from that coil to another AHU-contained component (including `mapsTo` port paths), and an AHU-owned observed temperature property in degrees Celsius, physically observed by a graph TemperatureSensor with an observation location on that AHU; its example threshold is explicitly instructional. `evaluate(rules, series) -> Evaluation`. A `Rule` binds an exact semantic `propertyId` and `unitIri`,
comparison, threshold, positive trailing `windowSeconds`, and `minimumSamples`. `PointSeries` carries
that property ID, unit IRI and timestamped numeric samples. `Evaluation` has one `RuleResult` per
rule (`ruleId`, title, state `healthy|fault|unknown`, `sampleCount`, explanation) and diagnostics.
Missing bindings, unit mismatch, invalid windows and insufficient finite in-window samples yield
`unknown` with focusable diagnostics; no implicit unit conversion is performed.
