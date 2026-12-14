# Authored control graph contract

All four published CDL crates are pinned to 0.2.0. The catalog reads the bundled
core declarations and published registry: all 132 elementary interfaces have a
registered executable implementation. No unpublished upstream changes are used.
Vocabulary presence and runtime support remain separate catalog fields.

ControlPortSpec carries dataType, dimensions, enumerationType and
enumerationMembers as well as the actual optional quantityKind/unit facets.
An unconstrained facet remains empty. The editor must not invent quantitative
properties for Boolean or enumeration connectors. Parameters retain typed
values, declarations, dimensions and enumeration authority.

ControlValue is `{type,value}` for real, integer, Boolean, enumeration, array,
string or expression. Runtime inputs support finite Real, safe Integer and
Boolean scalars and exact nested arrays. Authored execution parameters accept
supported literal values; unsupported expressions/types fail explicitly.

Persisted project fields are:

- `FunctionBlock.parameters?: Record<string,ControlValue>|null`.
- `FunctionBlock.layout?: Point|null` (application presentation metadata).
- `ProjectDocument.functionWires?: FunctionWire[]|null`.
- `FunctionWire = {id,from:{functionId,port},to:{functionId,port},property?:string|null}`.

Port names can identify a whole array or one-based indexed elements such as
`u[1]` and `u[1,2]`. The published ConfiguredInstance resolves actual dimensions.
A whole-array driver conflicts with a driver of any of its elements. Output
fanout is allowed; each input element has one driver.

Wire endpoints share one semantic Property through standard `hasOutput` and
`hasInput`. An explicit wire Property is preserved; otherwise the compiler emits
a stable source-output Property. It does not invent Function-to-Function
predicates. Connector names, typed parameters, wire identity and block layout
remain in the named application graph. Graph-only generation reconstructs them
without consulting serialized sourceProject JSON.

The compatibility supply-air composite uses standard S231 `Reals.PID`, with
explicit PI enumeration, reverseActing=false, and declared bounds. The generic
pipeline instantiates authored standard blocks and wires directly. Preparation
exports CXF, reads it with the published reader, requires identical typed Document
identity, and compiles that parsed graph with the published executor. Connection
ordering is canonicalized; array order, assignments and core declarations are
never changed to make the identity assertion pass.

Standalone `run_controls_graph` accepts explicit typed per-Property frames and
returns external and internal wire telemetry with concrete dimensions. It does
not imply physical plant simulation. The source WASM wrappers additionally
report official semantic validation separately; actual browser availability
requires rebuilding the module and verifying the exported API.

Four checked examples cover heating/cooling deadband, economizer changeover,
fan pressure with slew limiting, and indexed multi-zone supply-air reset.
Native behavior and CXF identity tests pass. Their Modelica exports require
external Buildings translation evidence. These are declared educational
sequences, with no Guideline36 or automatic physical fan/damper model claim.

The thermal adapter uses the same exported/read CXF session. Only actual
actuatable water-valve properties command hydraulic flow. Other outputs remain
typed telemetry. Exact Sensor observation points supply modeled temperatures;
unmodeled quantities require explicit standalone input frames. Physical
multi-sequence acceptance, full runtime-family cases, independent semantic
oracles and browser integration remain part of the active workplan.

## Standards-only graph profile

In addition to editor metadata, the default graph carries the actual standard
S231 block class as Function rdf:type, S231 Parameter records through
hasParameter, and typed value/label/isOfDataType fields. Nested arrays use ordered
RDF lists, preserving rank and order. S231 connector records use hasInput,
hasOutput, label and isConnectedTo as in the pinned published CXF writer.

This repository's explicit cross-vocabulary binding profile links each connector
to its exact S223 Property with rdf:value. Externally authored bindings additionally
reify the Function's S223 hasInput/hasOutput assertion with rdf:Statement,
rdf:subject, rdf:predicate and rdf:object. Internal wire endpoints carry their
Property reference and S231 connection without that marker. This distinguishes
root interfaces from internal wires, including externally exposed fanout. These
RDF links are an integration profile, not a claim that S223 or S231 prescribes
the bridge. No app predicate is required to recover these semantics.

The compatibility supply-air implementation emits its exact standard PID class
and explicit seven PI assignments, because that composite adds no other behavior.
Arbitrary composites are never relabeled as a PID. App metadata retains the
original editor implementation identity when present.
