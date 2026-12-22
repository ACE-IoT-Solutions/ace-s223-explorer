# Rust/WASM generated-artifact API

All functions are synchronous Rust operations behind the web worker; arguments and return values
are UTF-8 JSON strings. The browser renders outputs and handles files/presentation. It does not
reimplement graph compilation, template selection, fault evaluation, controls or physics.

The browser module requires WebAssembly bulk-memory support (`memory.copy` and
`memory.fill`), available in current Chrome, Edge, Firefox and Safari. The browser
build enables those LLVM instructions for copying model and ontology buffers;
native compiler settings and semantic checks are unchanged.

- `generate_artifacts(projectJson)`: returns `GeneratedArtifacts` from
  [`artifacts-generated.ts`](artifacts-generated.ts): `{diagnostics,brick,scene,svg,fdd,cdl}`.
  Each artifact is nullable independently; failed prerequisites yield focusable diagnostics rather
  than reference-shaped output. Successful Brick/scene/FDD artifacts may have additional nested
  diagnostics. `cdl` contains `cxfJson`, `modelica`, and source-property connector `bindings`.
- `evaluate_fdd(rulesJson, seriesJson)`: returns `Evaluation` from
  [`fdd-generated.ts`](fdd-generated.ts). Missing/insufficient data yields `unknown`; unit mismatch
  prevents evaluation. Series and rule timestamps/windows are JSON numbers in seconds.
- `simulate_project(projectJson, requestJson)`: returns `SimulationEnvelope` from
  [`artifacts-generated.ts`](artifacts-generated.ts), with nullable result, diagnostics, semantic
  report, and the conformance profile used to authorize the run.
  [`simulation-generated.ts`](simulation-generated.ts) defines all physical input assumptions and
  reported traces. [`../examples/simulation-request.json`](../examples/simulation-request.json) is a
  runnable educational request; it is not a hidden equipment calibration.
- `render_operator(sceneJson, seriesJson, optionsJson)`: returns `OperatorOutput` from
  [`operator-generated.ts`](operator-generated.ts). It consumes the independent native Scene,
  exact Property-IRI telemetry series, and explicit sample-clock/selection/APAR context.
  `quantityKind` and `enumerationKind` come from the Scene's RDF-derived bindings; clients
  cannot override them. Absolute and difference temperatures use the pinned QUDT conversion
  policy. Declared Boolean channels accept dimensionless zero/one and display true/false.
  Duplicate series, invalid timelines, future samples, and invalid selection/conversion yield
  distinct diagnostics and invalid quality; missing and stale values stay visibly distinct.
  `currentTimeSeconds` shares the series clock (including relative simulation time); no wall-clock
  origin is guessed. Native SVG uses portal semantic tokens with standalone light fallbacks,
  engineering service styles and arrows only for proven flow direction. The operator view uses equipment cards with readings at their owning equipment,
  independently of P&ID coordinates; the engineering P&ID remains separately available. Applicable fault outcomes outline the exact APAR handler, with all
  active rule numbers retained; input sensors are not inferred faulty from handler outcomes.
- `capabilities()`: declares implemented generator IDs and simulation scope, separately from
  semantic conformance. Structural success must never be displayed as official SHACL conformance.

Generation and simulation run the same cached official semantic engine used by `validate_project`.
They consume the compact validated inferred graph. A completed, applicable report with no violation
permits use; warning and info findings remain visible. `conforms`, `complete`, and `applicable` are
reported as independent facts. `validate_turtle` is read-only and preserves arbitrary RDF, including
graphs with semantic violations.
See [semantic-validation.md](semantic-validation.md) for the exact profile and failure behavior.

The original `validate_project`, `compile_project` and `migrate_project` APIs remain in
[`api.md`](api.md). v0 migration is deliberately frozen in `examples/legacy-v0.json`; it upgrades
an initial persistence format with no layout or semantic arrays, rejects unknown fields, and fills
only documented layout/empty-array defaults. It is not evidence of a historical released product.

Source RDF resource IRIs are retained inside generated artifacts. Browser diagnostic targets are
normalized to editor-local entity IDs so panels can focus the canvas. Modelica is independently
syntax parsed with pymoca 0.9.3; an external Buildings-library simulation comparison is separate.

Run `cargo run -p s223-wasm --bin export-artifact-types` to regenerate the TypeScript response
contracts; add `-- --check` to verify drift. Type declarations are grouped to avoid collisions between
scene points, FDD samples, and simulation samples. The CLI `generate-project` and `simulate-project`
commands exercise the same Rust pipeline; `validate-turtle` performs read-only semantic validation.
`scripts/check-wasm.mjs` compares actual WASM outputs to
native results and checks invalid-input guards.

CLI `validate-project` exits nonzero when exact SHACL conformance is false, even for warning or info
results. CLI `compile-project`, generation, and simulation use the graph usability policy
(complete, applicable, and no violation), matching the WASM export gate; this preserves the report's
exact `conforms` value without blocking warning-only models.

## Composable plant inputs and traces

`SimulationRequest.network` optionally supplies local `boundaryFlowsKgS`,
`nodeThroughflowsKgS`, `splitWeights`, `nodeVolumesM3`, `coilConductanceRatios`,
`pumpRatedFlowsKgS`, `edgeResistances` and `pumpHeads`; all types come from Rust.
Boundary flows are signed injections/extractions. An explicit boundary map supplies
that complete set; otherwise the legacy AHU adapter derives outdoor/exhaust rates
from each resolved supply throughflow and `outdoorAirFraction`. Recirculating air
needs a throughflow anchor. Split weights express prescribed air-flow ratios.
Water uses relative linear conductances and ideal constant heads, calibrated to
all-open pump ratings or explicitly supplied for multiple drivers. Valve commands
change conductance, including exact closure. These are declared teaching
assumptions, not hydraulic calibration inferred from S223.

Network targets are validated before medium scoping. `splitWeights` accepts known
air connections; `edgeResistances` accepts known water connections; pump heads and
ratings accept water pump nodes; throughflow drivers accept air nodes. Boundary
rates may identify either fluid, with only `air:`/`water:` qualifiers. Unknown IDs,
wrong target kinds/media, invalid qualifiers and duplicate node aliases return
targeted diagnostics. They are not silently ignored or overwritten.

Qualify dual-medium node IDs as `air:ID` or `water:ID`. Per-node volume overrides
apply to dynamic fluid volumes; prescribed DomainSpaces and ideal water reservoirs
have no thermal storage and reject positive volume overrides. Their actual balancing
energy and circulating mass are retained in named `boundaryExchanges`.

Every `Sample` contains `propertyValues`, `nodeTemperaturesC`, `edgeMassFlowsKgS`
and `controllerCommands`. The WASM point-series envelope maps each actual property
value, with its unit and identity, rather than copying aggregate supply/command
values across bindings. `nodeBalances` retains independently accumulated storage,
advection, coupling, boundary energy and residuals. Signed flow uses its actual
upstream state; thermal substeps include the sum of outgoing capacity rates and
all coupled UA terms.

Legacy `airPath`/`waterPath` fields are sorted node inventories, not traversal paths.
Singular legacy IDs are empty for ambiguous multiple-system cases. Temperature and
command scalar summaries have explicit `airSummaryLabel`, `waterSummaryLabel` and
`controlSummaryLabel` metadata; a null label means the quantity is not applicable.
Unmarked flat networks use labelled actual node means, not initial-input stand-ins.
Per-property sparks display their individual scale, numeric range and time extent.

The built-in `branched-air-water.json` plus `branched-simulation-request.json` runs
parallel air and water coils with two separately bound controllers. The same general
engine also accepts legacy requests and multiple independently anchored systems.
A missing/conflicting driver condition is a targeted input diagnostic; unknown
components remain unsupported explicitly.


## APAR, graph/control execution and physical experiments

- `apar_catalog()` returns the actual sourced28-rule definitions, required signals
  and operating modes. `evaluate_apar(instancesJson,seriesJson,parametersJson)`
  evaluates exact generated instances and actual point series, preserving
  applicability, unknown evidence, mode gates and persistence separately.
- `generate_from_graph(dataset,layoutHints)` and `simulate_from_graph(dataset,requestJson)`
  consume the RDF semantic source. Editor positions/waypoints are not placement
  inputs for the independent generated P&ID.
- `simulate_controls_project(projectJson,requestJson)` and
  `simulate_controls_from_graph(dataset,requestJson)` execute the typed exported
  CXF graph. A standalone control request has `steps`, `timestepSeconds` and typed
  Property inputs; it is not a physical plant request. CLI equivalents are
  `simulate-controls` and `simulate-controls-graph`.
- `simulation_inputs(projectJson)` returns native supported/unsupported status,
  named diagnostics and eligible fault target IDs/ranges. Browsers do not infer
  equipment classes from labels or construct measurement identities.
- Physical requests accept optional root `faults` and `occupied`. Faults describe
  explicit temperature offsets and stuck valve/damper positions while actual
  controllers remain active. The compatible legacy `network.faults` form remains
  separate; supplying both forms is rejected. Commanded dampers/fans require
  explicit supported physical assumptions or a diagnostic.
- `network.mixingDamper` specifies the mixing/relief model;
  `network.fanRatedPressuresPa` supplies positive rated fan-pressure assumptions
  for real pressure-feedback runs. These are educational inputs, not calibrated
  fan curves or commissioned settings. Boiler/Chiller plant primitives remain
  unavailable for physical execution, with explicit named diagnostics.
- `format_rdf(text,format)` accepts `turtle` or `trig` and returns a JSON-string
  prefixed presentation. Literal values, RDF identities and named graphs are
  preserved. Readable source viewers do not replace the exact exported dataset.

Actual DTOs: [simulation-generated.ts](simulation-generated.ts),
[control-runtime-generated.ts](control-runtime-generated.ts),
[fdd-generated.ts](fdd-generated.ts), and
[operator-generated.ts](operator-generated.ts). Physical sequence inputs are the
`sequence-*-plant-request.json` files; `sequence-*-request.json` files are standalone
control inputs. The long branched physical preset is
`branched-air-water-plant-request.json`.

Application terminology: an editor **port** is an authored endpoint record which
compiles to a ConnectionPoint; **ObservationBinding** is an application record
relating an observation's equipment, location and Property. Neither name asserts
a new Standard223 class or predicate.

## Physical solver progress

`simulate_from_graph` retains its synchronous final `SimulationEnvelope`. In a browser worker it
also calls the optional host hook `globalThis.__s223NativeProgress(sampleJson)` with coarse actual
reported `Sample` values (at most about 65 per run). Map keys use the same original RDF identities
as the completed trace. The hook receives solver samples; it does not receive partial conservation
summaries or a fabricated successful envelope. Environments without a hook can ignore progress.

The worker forwards each sample as `{id, identity, progress}` using the active simulation request
ID. Progress refreshes its idle timeout and leaves the final-result promise pending. Cancelling
physics clears those requests and their callbacks; messages from a previous worker are ignored.
The browser keeps the latest sample separately from completed simulation results, so request
annotations on native model connections can update while the solver runs.

The native `s223_plant_sim::simulate_validated_with_progress` observer sees each actual reported
sample without changing integration, controller state or the final result. The existing quiet
entry points use the same solver with a no-op observer.

## Execution revisions and requested workspace layers

Worker protocol revision 6 adds `EditorResponse.presentationOnly`. Rust compares
all typed model fields after excluding only equipment, Function, System and Zone
coordinates and connection waypoints. The final editor response recomputes this
proof after generated-control refresh. The browser uses it to retain valid physical
runs through geometry edits and their Undo/Redo transitions. Every unclassified or
semantic update invalidates execution. Automatic updates reuse the exact revision
and request's existing attempt, including a stopped or failed attempt; explicit Run
always creates fresh solver state. Model compilation and RDF exports still update
for geometry edits.

`generate_workspace_layer(dataset, layer, hints)` evaluates a requested consumer
and native dependencies. HMI includes Analytics and RDF; Simulation includes
Analytics and RDF; Control includes Guideline 36 and RDF; Brick includes RDF.
Other consumers remain explicitly `pending` and carry no evaluated coverage
claim. Successful or failed evaluations accumulate only for the exact dataset and
hint strings. `generate_workspace_layers` completes all consumers;
`generate_workspace_stages` also ensures all consumers before baseline evidence.
Deletion preflight requests full generation to retain complete use/impact warnings.
Static Brick/RDF navigation does not start a physical run.

## Native operator typography and callouts

Worker protocol revision 7 adds `spatialSvg`, `spatialWidth` and `spatialHeight`
to the operator response. Rust lays out the live callouts against equipment,
caption, frame and connection bounds, with wrapped labels and separate values.
The SVG viewBox includes annotation space. A single exact-scene template cache
reuses the static background and obstacles; readings are recomputed for each
sample request. The browser decorates fan state and injected-fault descriptions
without calculating callout positions.

The reading summary orders connected equipment before isolated reading sources,
uses separate card-edge terminals per service, and retains direction arrows only
where the source graph proves direction. Static model values remain in the typed
reading output and the existing design-values disclosure, rather than being
repeated as live summary rows. Property identities, units and quality states are
retained in both renderings.


Worker protocol revision 8 replaces `G36SourceCanvas.svg`, `width` and `height`
with canonical `cxfJson`, exact root-relative `scopePath`, model Property
`bindings`, and attached `functionIds`. The npm inspector and diagram packages
own source visualization. S223 provenance uses exact JSON-encoded root-inclusive
instance/connector IDs. See [shared CDL visualization](../docs/shared-cdl-diagrams.md).

## Worker-owned datasets (worker protocol 9)

`retain_dataset(source, session)` returns an opaque session-scoped handle and a
`prepared` flag. It retains the immutable graph/report or the original preparation
diagnostic; a handle does not imply graph conformance. `invoke_retained_dataset`
accepts that handle, an allowed operation and a JSON array of remaining string
arguments. Current operations are `generate_workspace_layer`, `workspace_manifests`,
`inspect_guideline36` and `simulate_from_graph`. Their values, input diagnostics and
simulation progress retain the stateless export contracts. Stateless exports
remain supported.

A worker accepts at most three live handles. Callers release unused handles with
`release_dataset`; native code never silently evicts a live handle. Session
identifiers belong to one worker, IDs are not reused, and malformed/released or
foreign-session handles fail explicitly. Registration failures do not consume a
handle. Failed RDF preparation can be retained so each consumer still emits its
original diagnostic shape.

The mechanical browser channel sends source text once per retained revision per
worker, uses LRU release between completed operations, and fences queued or late
results after worker cancellation/restart. A restarted worker receives a new
session and fresh registrations. The editor and physical worker retain separate
registries. Saved projects and RDF contain source identities, never runtime handles.
