# A13 ontology catalog coverage

Ontology source: `ontology/223p.ttl`.

Counts are computed from the pinned RDF graph at generation time (subclass closure for Equipment, Sensor, Connection; `Domain-*` vocabulary for domains). The equipment subclass count is the count in the currently pinned ontology; it differs from the historical 112-class planning baseline.

| Ontology category | Classes in pinned file |
|---|---:|
| Equipment subclasses | 112 |
| Sensor subclasses | 18 |
| Connection subclasses | 27 |
| Domain classes | 10 |
| All declared S223 classes | 582 |

The catalog contains 95 authoring templates covering 74 equipment classes, 18 sensor classes, and Connectable templates. `PressureSensor` appears twice to offer differential-pressure setup with a `hasReferenceLocation` requirement.

51 additional templates are discovered automatically from concrete Equipment/Sensor subclasses and expressed supported-media port minima. Classes whose required medium cannot be authored are retained in the coverage report with the reason, rather than assigned an invented medium.

Simple port minima, point kinds and constrained media are extracted through the classes' SHACL inheritance. Complex alternatives remain checked by the complete independent SHACL gate; they are not replaced by this template extractor. Template constraints are extracted and checked against the template hints during generation. Stable IDs, legacy port names, boundary role hints, and the UI's limited media key vocabulary remain reviewed metadata in `ontology/catalog-hints.json`.

Catalog presence enables authoring only. It does not imply plant simulation support; simulation reports unsupported equipment explicitly. Differential-pressure measurement currently maps to `PressureSensor`, because the pinned ontology has no separate `DifferentialPressureSensor` class. The Rust catalog exposes `requiresReferenceLocation`, sensor classification and quantity-kind constraints extracted from the pinned shapes. The compiler supports electrical Conductor connections, explicit water services, DomainSpace/Zone/PhysicalSpace metadata, enumerated/quantitative properties and BACnet references. Other signal/energy media remain outside the accepted editor keys. Schema/native support is distinct from final browser and independent-oracle acceptance.

Run `python scripts/generate-catalog.py --check` to detect drift. The generator checks required class IRIs and every expressed port minimum/media rule against the pinned `ontology/223p.ttl`.

## Current authored fixture inputs

Exact source/project/module hashes and graph paths are in `verification/a13-inputs.json`. Historical inputs are archived in `verification/followups/historical-a13-inputs.json`; existing historical lesson excerpts retain their original source pins.

| Model | Asserted triples | Native AF additions | Findings | Independent evidence |
| --- | ---: | ---: | ---: | --- |
| single-duct-vav | 341 | 290 | 0 | exact TopBraid graph/findings |
| branched-air-water | 601 | 523 | 0 | exact TopBraid graph/findings |
| hot-water-plant | 192 | 152 | 0 | exact TopBraid graph/findings |
| chilled-water-plant | 192 | 152 | 0 | exact TopBraid graph/findings |
| economizer-dual-path | 431 | 344 | 0 | exact TopBraid graph/findings |
