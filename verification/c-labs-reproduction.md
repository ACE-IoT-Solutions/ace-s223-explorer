# C learning labs: physical assembly source alignment and runtime history

## Current physical-AHU source expectations (2026-12-03)

The current labs use **Load reference** and **Load branched example**. The reference
AHU is physical AirHandlingUnit Equipment with eight direct contained components,
including the valve; the branch has sixteen including both valves. Pump, VAV and
served space are outside. Child boundary interfaces map to corresponding AHU ports;
reference valve water-in maps to chilled-water-in and coil water-out maps to
chilled-water-out. The VAV's contained damper also retains mapsTo.

The physical frame opens **Physical containment**, **Directly contains**, **Port
mappings**, **Owned properties** and **Control functions** inspector controls.
Reference measured supply temperature and setpoint belong to AHU; the observation
location resolves through mapped fan outlet. Branch measurements belong to fan/fan-2;
control hosts and setpoints remain AHU. Brick presents AHU/hasPart from graph
containment, without manual Brick containers or a synthetic logical System.
Logical System/hasMember remains supported in the retained system-only example.

Root-supplied native pinned-profile checks report **236 inferred / zero findings**
for reference and **428 / zero** for branched. Current lab instructions use 236.
Independent oracle and rebuilt physical-assembly browser/hosted gates are root-owned.
The older stage evidence below is historical, not a claim about this new release.

## A9 rebuilt runtime acceptance

The course still contains five labs. Its simulation lab now uses **Load branched
example**, **Air and water network run**, the bound-property traces, local
conservation ledgers and named boundary exchange. It changes `air-to-coil-a` from
weight 1 to 2 while retaining `air-to-coil-b` at 1 and compares the returned flows.
The current `labs.spec.ts` retains the reference regression and adds this branched
flow, controller-property trace and ledger check. Root executed all six lab
regressions against the rebuilt Rust module in both complete browser suites:
25 development checks pass and 24 production checks pass (the separate mocked
remote-delivery check is skipped in production). See
[`release-browser-dev.log`](release-browser-dev.log) and
[`release-browser-production.log`](release-browser-production.log).
Both controllers provide 61 actual property samples; the air split changes from
1:1 to 2:1, with finite local residuals and named boundary exchanges. The separate
[`a9-wasm-parity.json`](a9-wasm-parity.json) also verifies native/WASM agreement
for every node, connection, controller and property trace plus a volume mutation.

All numeric observations below belong to the **pre-A9 reference-only solver**.
They are historical evidence, not fixed expected values for the new generic
network equations. The updated model supports its declared branch/multiple-circuit
component set with explicit flow/head/volume assumptions. Unsupported or
underspecified inputs diagnose; zone return and water reservoirs remain prescribed
boundaries. The prior blanket branch rejection no longer describes current scope.

## Historical pre-A9 browser observations

Verified on 2026-12-02 against development and built-production Chromium. The five flows in
[`labs.spec.ts`](../web/tests/browser/labs.spec.ts) use the visible Editor **Load reference** action,
then only controls present in Editor and Generated. Run from `web/` with
`npx playwright test tests/browser/labs.spec.ts`.

## Observed outputs

- **Lossless exchange:** Compiled reference Turtle includes inferred connectivity and
  recovers the editable reference after New project / Import Turtle. An arbitrary
  statement is instead preserved read-only; Validate RDF reports no supported S223
  model, Compile model stays disabled, and the statement survives download and
  reload. Return to editor restores editing. This fifth lab was added and reproduced
  by the coordinator after the worker's four-flow handoff.

- **Reference graph and topology:** The loaded project title is `Single duct VAV with chilled water`.
  Compilation reports **Conforms to checked shapes** and **0 findings**. Moving the coil's **Layout
  X** to 700 changes that coordinate while the full `connections` array remains byte-for-byte equal
  as parsed JSON. Generated Turtle contains `contains`, `mapsTo`, `hasObservationLocation`,
  `hasInput`, and `hasOutput` statements.
- **Validation artifacts:** The authored, inferred, and SHACL report buttons download three distinct,
  nonempty Turtle artifacts. The reference inferred Turtle has **238 statements**; the report RDF
  includes `ValidationReport`. These counts describe this reference graph under the pinned profile.
- **Generated views:** Brick reports version **1.5.0** and displays the S223 AirHandlingUnit mapping
  as Brick class alias **AHU**. The supported view includes source IDs, a Brick VAV, and the REC HVAC
  space presentation. It reports `UnsupportedBrickMapping` for the S223 Junction; the projection
  does not infer a Brick feed through that Junction. The P&ID contains the temperature sensor and a
  source-linked `supply-temp` binding. Evaluating the default empty series yields **unknown**. The
  generated control binding table contains `u_s`, `u_m`, and `y`, including the output property
  `cooling-valve-command`.
- **Physical simulation:** The default request completes with **61 reported samples** from 0 to 900 s.
  It reports final supply air **19.93 °C** (range 18.920–30.000 °C), coil water **12.08 °C**
  (6.000–12.085 °C), and cooling command **1.00 fraction** (0–1). Air, water, and combined energy
  residuals are respectively **−9.313e−10 J**, **9.313e−10 J**, and **9.313e−10 J**; total cooling
  energy is **5,453,536.367 J**.
- Changing only **Outdoor air fraction** from 0.2 to 0.5 and rerunning changes the returned trends:
  final supply air is **21.24 °C** (20.006–30.000 °C), coil water is **12.65 °C** (6.000–12.648 °C),
  cooling command remains **1.00 fraction**, and total cooling energy is **5,920,191.622 J**. The
  residuals remain near zero (air **−2.794e−9 J**, water **3.725e−9 J**, combined **0.000e+0 J**).

The simulation values use the explicit example request: outdoor air 30 °C, prescribed return air
24 °C, initial supply 30 °C, chilled-water reservoir 6 °C, 0.2 kg/s water flow, 1 kg/s air flow,
and coil conductance ratio 0.8. The 24 °C return temperature is a prescribed boundary, not a zone
prediction. The ratio is UA/Cmin, not heat-exchanger effectiveness. The solver's tested scope is
the then-supported two-stream AHU and one closed water ring. Its former branch rejection
is superseded by the A9 implementation described above.
These observations are implementation results for this declared reference request, not site
calibration or operational evidence. See [`cdl-simulation.md`](cdl-simulation.md) for solver scope
and physical assumptions.

## Verification

The final scoped development and built-production runs passed all **5 lab tests**, covering topology/layout
separation, three RDF downloads and inferred statement count, generated Brick/graphic/FDD/control
views, a simulation input perturbation and lossless RDF exchange. Actual emitted worker/WASM
assets were exercised in production preview. No external result service was used.

## Historical System-only runtime stage

Domain runtime evidence supplied by root for the prior System-only release: WASM matches
reference 223 and branched 415 inferred triples, exact graph/field comparisons and
native parity. System-only browser/hosting subsequently passed at the source
revision recorded by root; these counts do not describe the current physical AHU.
