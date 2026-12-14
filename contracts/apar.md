# APAR library and temporal evaluation

The 28 logical expressions follow NIST TN1924 Table 2, pinned in
[ontology/fdd/sources.json](../ontology/fdd/sources.json). Mode detection, EWMA
reset and temporal delays follow NISTIR7365 Appendix1. `apar_catalog()` exports
each exact expression, applicable modes, required channels and citation.
These are research APAR rules, not Guideline 36 AFDD or commissioned alarms.

The sources differ: IR7365 Appendix1 swaps the numbering of mixed-air
high/low rules 26/27, uses a different outdoor-fraction expression, and suppresses
saturation-only rules 4/14/20 while the corresponding temperature-error alarm is
active. This implementation consistently uses the later TN1924 Table 2 expression
and numbering, including independent saturation advisories. Rule 28 uses a rolling
hour, preventing reset-boundary artifacts from nonoverlapping hourly counters.
No enthalpy extension is invented; Table 2's changeover test is temperature-based.

`RuleSet.aparInstances` contains every matching downstream supply outlet. Each
instance records the actual AHU/System, exact ConnectionPoint and uniquely bound
semantic property IDs. Supply must be observed at a fan outlet or its actual
mapsTo boundary downstream of a connected coil. An AHU-owned sensor location is
insufficient. Outdoor/return measurements use actual CP roles, mixed air uses an
observed two-inlet Junction outlet, and setpoint uses `hasSetpoint`. Cooling
Function output must consume that exact measurement. Heating and mixing-damper
commands require explicit Actuator/actuates/actuatable-property facts. Fan proof
uses `hasAspect Aspect-OperatingStatus`; occupied proof is the handler's
`Occupancy-Occupied` property. Missing/ambiguous channels remain explicit; absence
of a heating coil does not silently manufacture a zero heating command.

`evaluate_apar(instances_json, series_json, parameters_json)` is the WASM boundary.
Its native counterpart takes typed instances, PointSeries and AparParameters.
There are 28 explained results per instance, with fault/healthy/unknown state,
mode and continuous violation duration. A separate `applicability` field is
`applicable`, `notApplicable`, or `unknown`, with `prerequisiteReason`.
A known incompatible mode or absent graph sensor is not applicable; a bound
sensor with missing samples has unknown data evidence. Temperature series convert through the
shared pinned QUDT helper to Celsius; normalized commands/proofs convert to
UNITLESS. Percent commands are therefore supported. Boolean proof samples must
be exactly 0 or 1. Parameters expressed as temperature differences use Celsius
increments; no absolute-temperature offset is applied to a difference.

The default cadence is 60 s. Exact timestamp alignment is required; there is no
interpolation or stale-value carry-forward. Fan-off/unoccupied periods, missing
command proofs and gaps reset temporal evidence. Occupancy/fan startup delay is
90min, stable-mode delay 60 min, then violation persistence 60 min. Mode transitions
reset EWMA and rule persistence. A single false/missing condition resets that
rule's timer. A mean crossing a threshold is insufficient to prove persistence.
Rule 28 counts actual mode transitions and requires a full observed hour before
reporting a healthy count; a known excess can fault sooner.

Recommended defaults are independently adjustable: heating/cooling/damper
thresholds 0.02, temperature tolerance 2°C, outdoor fraction tolerance 0.3,
supply/return fan rises 1.1°C, minimum outdoor/return difference 5.6°C,
maximum 7 transitions/hour and EWMA weight 0.1. Minimum damper position, minimum
outdoor fraction and economizer changeover temperature are commissioned inputs
and intentionally have no fabricated defaults. The damper command is normalized
as `(position-minimumPosition)/(1-minimumPosition)` before mode/rule evaluation.
Rules 2/18 become unknown when temperature separation is insufficient or minimum
outdoor fraction is missing; rules 9/15 require changeover temperature.

Current verification distinguishes numerical/temporal witnesses from physical
sequence acceptance. Focused native tests cover all 28 fault/healthy/missing
conditions, timing resets and affine units. Graph matching, real plant fault
injection, all physical operating modes and final WASM/browser parity are tracked
separately in the follow-up ledger; they are not established by those arithmetic
tests alone.

## Instrumented physical checkpoint

The staged instrumented AHU declares actual outdoor/return/mixed/supply Sensor
CPs, generic standard PID/limiter valve outputs, minimum damper command, and
authored fan-running/occupied values. Those proofs are declared scenario values,
not fabricated Sensor observations. Every APAR channel is discovered from RDF.
Actual temperatures are traced even when no Function consumes them; static
Boolean proofs use the shared supported EnumerationKind mapping.

Official semantic evaluation has zero findings. Physical6°C vs24°C cold-reservoir
runs give healthy vs persistent APAR25 fault while preserving conservation and
all cited default delays/uncertainties. The15-second cadence uses an EWMA factor
converted from the original60-second filter response; declared minimum damper/
outdoor fraction and changeover are commissioned teaching assumptions. No
injected binding or replacement command/status series is used in this witness.

This does not close A16: every rule still needs a physical healthy/fault witness
with actual modeled prerequisites. Sensor-bias feedback, commanded-vs-actual
stuck valves, damper mixing/flow and fan heat/work mechanisms remain implementation
work. Fan pressure or damper dynamics are not inferred from a declared status.

Current release physical replay retains the reviewed sixteen unchanged-controller
fault/operating scenarios and the actual stable/unstable thermal-feedback pair
for rule 28. Every case archives all 28 detector outcomes and its complete native
trace, model and request. External validators check every distinct source graph,
with a malformed-Fan negative. These eighteen scenarios establish their stated
operating and detection limits; physical coverage of every detector rule is not
claimed. Earlier forced-command witness captures remain dated historical evidence.
