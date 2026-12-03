# Physical AHU containment and rendering

The default `ahu` is `s223:AirHandlingUnit`, a subclass of Equipment. Its actual
components are related with `s223:contains`; their `containedIn` fields compile
to those facts. Eight direct components belong to the reference AHU: mixing
Junction, filter, coil, valve, fan, sensor, and outdoor/return dampers. The
branched AHU contains sixteen components including both coil control valves.
The pump, served VAV and DomainSpace remain outside the AHU. The VAV retains its
own contained damper. No logical System is added solely to draw these containers.

AHU ports belong to the physical Equipment. Child-to-parent `mapsTo` connects
component interfaces to those ports; the reference water inlet maps to the valve
inlet, followed by the internal valve-to-coil connection. Air and water topology,
controller bindings and physical component states remain explicit. The reference
supply-temperature property belongs to the AHU with its mapped fan measurement;
branched measurements retain their distinct fan/fan-2 owners.

Scene frames derive from RDF containment, including nested physical assemblies.
They retain Equipment identity, class IRI, ports and point bindings while hiding
the duplicate flat aggregate glyph. `kind` distinguishes `physicalAssembly` from
separately authored `logicalSystem` frames. Boundary aliases include the complete
mapsTo chain; visible continuations end on leaf ports. External connections use
the outermost crossed boundary, including intermediate nested aggregate aliases.
Logical Systems and legacy assembly documents remain supported separately.

The default documents contain 365/623 asserted triples. Immutable final snapshots:

| Model | SHA-256 |
| --- | --- |
| `corpus/portal-reference-physical-ahu-fd0ed9799330.ttl` | `fd0ed979933062049a7cdbcc6b08e20faab2fe25f01172e1a1422b943deb37bd` |
| `corpus/portal-branched-physical-ahu-3a31e777bb31.ttl` | `3a31e777bb3105970f69ee9c9460e35fcb10eb9c832122ae126737cc7b21d5b6` |

Independent TopBraid results: reference 236 inferred triples / zero findings;
branched 428 / zero, both conform. See `physical-reference-final-topbraid` and
`physical-branched-topbraid`. All twelve complete asserted/inferred graph and
finding-field comparisons also pass for these models and three published models
(`physical-reference-equivalence.log`). Earlier snapshots remain immutable stage
history, including the reference before its internal pipe route was cleaned up.

The recorded Rust 1.85 workspace gate passes 126 tests plus formatting, generated
types, dependency direction and wasm32 checks (`physical-release-rust.log`).
Actual Node 22 WASM reference compilation/validation and native artifact/simulation
parity pass (`physical-wasm-runtime.json`); the branched property/node/edge/control
parity and volume-mutation checks also pass (`a9-wasm-parity.json`). Independent
pymoca syntax checks verify both one- and two-controller exports. Final browser
and hosted release evidence is recorded separately.
