# C9 reviewed-item reconciliation with staged backend contracts

Reviewed 2026-12-03. The 15 post-independent-review corrections still agree with
their taught sections and the current source-stage semantic contracts. No key or
question meaning changed during this reconciliation; bank 6 remains unpublished.
This is coordinator source QA, not practitioner or final runtime acceptance.

| Reviewed IDs | Teaching/source fact checked | Backend reconciliation |
| --- | --- | --- |
| iri-vs-label | lesson-1-rdf-identity; W3C RDF identity differs from labels | Graph-only APIs preserve original source IRIs; a layout label is not a replacement identity |
| semantic-ecosystem-haystack | lesson-1-semantic-ecosystem; primary Haystack ontology + types/formats/APIs | No claim of a Haystack importer or protocol runtime; source concepts remain accurate |
| semantic-ecosystem-alignment | lesson-1-semantic-ecosystem; definitions/mappings do not follow from labels | A17 mapping is qualified and source-linked; the key does not promise arbitrary ontology equivalence |
| ports-purpose, connection-resource-purpose | lesson-2-interfaces; pinned ConnectionPoint versus Duct/Connection | Current graph-only projection retains actual CP owners, media and conveying resources |
| cnx-inference-purpose | lesson-2-asserted-inferred; pinned symmetric cnx versus connectedTo/hasConnectionPoint/connectsThrough | Actual A13 independent inferred excerpt at lesson2 retains these graph perspectives; no measured-flow claim |
| junction-class-distinction | lesson-3-assemblies-systems; Junction is Connectable, not Equipment | Physical contains and logical System membership preserve actual class identity |
| zone-domainspace, physicalspace-nesting | lesson-3-space-zone; Zone groups domains; PhysicalSpace contains physical spaces and encloses DomainSpace | Hot-water plant emitted graph and independent report explicitly witness those different relations |
| shacl-shapes-purpose | lesson-4-shacl-reports; validation constraints differ from rule derivation/report/import scope | Current graph-only generators preserve semantic findings while reporting artifact prerequisites; no claim that shape checks repair field facts |
| rdf-preserve-unfamiliar, inference-rule-scope | lesson4 exchange/report concepts; preservation and rule conclusion limits | Updated control contract separates standards default graph from named application metadata; TriG/UI recovery still needs actual browser proof |
| enumerated-occupancy | lesson-5-property-kinds; EnumerableProperty has an enumeration value | A13 hot-water occupancy resource is actually enumeration-valued; APAR proof conversion must not redefine the RDF property class |
| sensor-location-inference | lesson-5-observation-location; exact AHU supply-outlet CP | Current control/FDD contracts require this actual CP; branch measurements remain distinct fan outlet CPs. Staging setpoint21°C does not change observation identity |
| brick-point-v-sensor | lesson-6-points-feeds; scoped information Point versus physical Sensor role | A17 source Point projection retains property source identity; the key does not imply every Brick Point has a physical Sensor counterpart or force one shared IRI |

## APAR and reference reconciliation

The FDD lesson is now centred on the28 NIST APAR expressions with primary sources
from `ontology/fdd/sources.json`, a synthetic rule27 calculation and explicit
operating/temporal prerequisites. It distinguishes missing bound samples from
known inapplicability and does not claim a fourth serialized state or verified
browser library. A reported producer acceptance gap led A to add separate
applicability/prerequisiteReason fields; native/WASM/browser validation is pending.

The source reference setpoint is staged at21°C, with1800s default request and
unchanged physical inputs. The old7866 graph remains an immutable13°C-era source
snapshot; no snippet is relabeled as the final reference. The displayed selected
triples do not include the old numeric setpoint, so their relation teaching is
unchanged pending final hash/oracle refresh. The question using18°C measured and
13°C desired is a hypothetical process distinction, not a claim about the portal
reference setting. No question requires900s,61samples,13°C regulation or an
unverified APAR/Brick/CDL feature.

`model-basis.html` now derives the two-mixed-tank effectiveness ceiling and original
full-open20.02°C steady limit. `scripts/check-coil-reachability.py --check` verifies
the analytic record/current request hash. This is not a controller trajectory test.
Published controller integration, actual rebuilt module and browser regulation
remain separate A18/release gates. C10 updated flow drafts use actual UI source
labels while preserving pending runtime/independent-person acceptance.
