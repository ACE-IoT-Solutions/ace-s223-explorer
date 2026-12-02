# AHU as an explicit S223 System

The default reference and branched examples declare `ahu` as a logical
`s223:System`, with its actual Equipment/Junction components as `hasMember`
resources. There is no separate aggregate `AirHandlingUnit` equipment asset in
these defaults. The physical `AirHandlingUnit` class remains Equipment in the
pinned ontology; the change does not invent a subclass relationship to System.

`hasBoundaryConnectionPoint` references actual member ports, including ports
reachable through nested membership. The System does not own fabricated ports.
The reference supply-temperature property belongs to the fan; its sensor observes
that property at its physical location. The setpoint belongs to the System, and
the control Function uses an application host association to that System.

The optional project `systems` field remains absent in legacy serialization.
Validation covers ID collisions, unknown/duplicate members, DomainSpace members,
empty groups, membership cycles, transitive-member boundary ownership, and
assembly associations. The optional application `assemblyEquipmentId` preserves
the physical assembly pattern in `examples/physical-air-handler-legacy.json`.
It emits `app:assemblyEquipment`, an application presentation relation. Such an
assembly can share a System frame; the default examples do not require it.

Native simulation resolves flow adapters from graph-proven System member
boundary ports. Nested Systems exposing the same resolved boundary do not add a
second driver. Empty or unrelated System declarations preserve the legacy
physical-AHU adapter. Ambiguous multi-supply defaults require explicit flow
assumptions. Control and measurement bindings use actual physical member nodes.
Native tests cover these cases and a no-aggregate closed-loop cooling response
with conservation checks.

Scene frames derive membership from RDF, with project coordinates as layout
hints. System-owned point bindings retain the System IRI. External connections
snap to boundary anchors; internal connections keep their member endpoints.
Dashed `memberPaths` are presentation continuations, not new RDF connections.
Nested frames enclose their children and use the outermost exposed boundary for
external crossings. Generated Brick maps the logical resource to `brick:System`
and membership to REC `includes`; it does not fabricate a physical AHU class.
FDD discovery resolves the declared supply boundary, actual measured property,
hosted control binding, and connected coil.

Final immutable compiler snapshots for independent semantic validation:

| Model | SHA-256 |
| --- | --- |
| `corpus/portal-reference-system-only-41616ca291d0.ttl` | `41616ca291d008efd6f69672835db7600ca30a6baef61627a58efc4bcff3bc83` |
| `corpus/portal-branched-system-only-d1a5f3719c9f.ttl` | `d1a5f3719c9fcf85f3a263ec88e4101826fb2bcb51baa046c117415b8daa40cc` |

Independent full-source Jena/TopBraid validation passes both final snapshots:
reference 223 inferred triples, zero findings, conforms true; branched 415,
zero, true. Evidence is in `system-only-reference-topbraid` and
`system-only-branched-topbraid`. Earlier b7a/558 System-plus-physical-assembly
snapshots and their oracle directories remain immutable historical evidence.
Final native/WASM equivalence, editor browser checks, and hosted release checks
are recorded separately in the release acceptance record.
