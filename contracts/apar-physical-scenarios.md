# APAR physical acceptance evidence

The instrumented AHU discovers all10 channels from RDF. All28 rules now have
actual native thermal/measurement healthy and fault witnesses, and all56 authored
scenario graphs independently pass the native pinned official AF/SHACL engine.
External-oracle replay now independently validates all56 source cases (15 unique
sourceproject hashes); browser and final release acceptance remain separate.
Formula-series unit witnesses are not used as physical evidence.

Four explicit mechanisms have native physical proofs and support the matrix:

1. `NetworkParameters.faults.temperatureSensorBiasC` offsets apply before both controller feedback and reported
   observation, retaining unbiased node temperatures as ground truth. Bind each
   offset to an actual Temperature Property and CP; reject unknown/nonthermal
   targets. Post-processing a replacement series is not a physical witness.
2. `faults.stuckValvePositions` override actual hydraulic conductance without changing
   the commanded Property trace. Reject unknown/off-path targets and out-of-range
   positions. Commanded and actual actuation must remain distinguishable.
3. Optional `NetworkParameters.mixingDamper` maps its actual position into the
   outdoor fraction and conservative outside/zone boundary flows at fixed rated
   supply flow. Command and stuck position are distinct. It must diagnose
   conflicting explicit boundary assumptions and ambiguous multi-system topology;
   it must not silently overwrite them. No calibrated pressure curve is implied.
4. Optional `NetworkParameters.fanSensibleHeatW` is a real external energy source at the fan node,
   accumulated in node/global conservation and named external exchanges. Rated
   flow and on/occupied proofs remain explicit scenario assumptions. This is not
   a simulated fan-pressure curve or fan motor model.

Each recorded case must retain project/request/source hashes, all RDF-discovered
bindings, true node temperatures, measured values, commanded/actual positions,
mode/applicability, complete APAR results and conservation. Sensor/actuator faults
are configured inputs to the physical/measurement mechanism, never substitute
APAR bindings or fabricated command/status series. Use default cited persistence;
commissioned values and data cadence must be explicit.

| Rule | Mode | Physical fault witness | Negative/healthy witness |
| --- | --- | --- | --- |
|1|Heating|Uncommanded cooling through a leaking cold-water valve lowers supply below mixed air|Closed cold valve with normal heating/fan heat|
|2|Heating|Stuck mixing damper produces excessive actual outdoor fraction|Actual minimum outdoor fraction|
|3|Heating|Stuck-closed hot valve makes actual PID saturate with insufficient supply temperature|Commissioned hot loop regulating with headroom|
|4|Heating|A failed command source forces maximum heating and drives real hot-water flow|Normal partial heating|
|5|Economizer|Warm outdoor boundary while controller remains in economizer mode|Favorable actual outdoor boundary|
|6|Economizer|Unwanted hot-valve flow or warm outdoor operation raises supply above return bound|Normal mixing/fan heat without coil commands|
|7|Economizer|Uncommanded hot/cold valve flow changes actual supply-to-mixed rise|Closed coils with declared normal fan heat|
|8|Full outdoor cooling|Actual cold outdoor boundary with inappropriate cooling/economizer command|Outdoor boundary within applicable cooling range|
|9|Full outdoor cooling|Outdoor boundary above commissioned changeover|Outdoor boundary below changeover|
|10|Full outdoor cooling|Stuck outdoor damper admits return air despite full command|Actual full outdoor position|
|11|Full outdoor cooling|Warm cold-water reservoir or abnormal sensible fan heat raises supply|Cold water and normal fan heat|
|12|Full outdoor cooling|Unfavorable outdoor/water boundary raises supply above return bound|Favorable cooling operating point|
|13|Full outdoor cooling|Maximum actual cooling with warm available water cannot meet setpoint|Actual partial demand with adequate water/UA|
|14|Full outdoor cooling|Sustained actual maximum cooling demand|Partial cooling demand|
|15|Minimum outdoor cooling|Favorable outdoor boundary but minimum outdoor command|Unfavorable outdoor boundary requiring mechanical cooling|
|16|Minimum outdoor cooling|Wrong water temperature or excess fan sensible heat|Normal cold loop/fan heat|
|17|Minimum outdoor cooling|Insufficient cooling at warm boundary|Regulated cooling operating point|
|18|Minimum outdoor cooling|Stuck outdoor position changes actual fraction|Actual commissioned minimum position|
|19|Minimum outdoor cooling|Maximum cooling with warm available water produces actual setpoint error|Commissioned cold loop regulating|
|20|Minimum outdoor cooling|A failed command source forces actual maximum cooling|Partial demand|
|21|Invalid/floating|Both hot/cold flow with partial economizer command|Stable floating mode without conflicting commands|
|22|Invalid/floating|Actual simultaneous heating/cooling commands and flows|Stable floating mode|
|23|Invalid/floating|Heating with nonminimum outdoor command and actual flow|Stable floating mode|
|24|Invalid/floating|Mechanical cooling with partial economizer command/flow|Stable floating mode|
|25|Any|Actual warm-water fault persistently misses supply setpoint (already verified)|Actual cold-loop regulated case (already verified)|
|26|Any|Negative mixed-air sensor calibration fault; true mixing remains inside boundary temperatures|Unbiased actual mixed-air observation|
|27|Any|Positive mixed-air sensor calibration fault; retain true temperature|Unbiased actual mixed-air observation|
|28|Any|Excessive actual P gain produces sustained thermal-feedback mode cycling|Commissioned physical loop observed for a full hour|

A target-rule negative case must disclose all other rule outcomes. In particular,
invalid-mode conflict rules must not be labeled an overall healthy plant merely
because one expression is false. Missing prerequisites and operating exclusions
remain NotApplicable; missing required samples remain Unknown. Fan pressure is
not an APAR input here and no fan-pressure physical reproduction is claimed.

Earlier native checkpoints: physical rules26/27 use actual -10/+10C calibration
offsets, unchanged true thermal node temperatures and all10 RDF-discovered
channels. Zero-offset cases are Healthy; fault cases persist with the cited
startup/mode/rule delays. Full traces and all28 outcomes are preserved in
`verification/followups/apar-sensor-physics/`. Rule25's real warm-water case remains
separate. The complete matrix is recorded separately below.

The mixing model is explicitly `outdoorFraction = minimumOutdoorFraction +
(1-minimumOutdoorFraction)*actualPosition`, at the request's rated supply mass
flow. It requires one actual outdoor damper, downstream fan and served zone;
command input must be the actual graph-owned dimensionless actuation Property.
It replaces the global fixed outdoor fraction only when explicitly enabled and
rejects explicit boundary/throughflow maps or ambiguous topology. A stuck-damper
fault without this model is an error. Commanded and actual positions have separate
traces. This assumes a linear position/fraction relationship, not a pressure law.
Native zero-command/minimum0.2 gives25.2C mixed air for30C outdoor/24C return;
actual stuck-open gives30C with the same command and conservative flows.

Fan heat is nonnegative declared watts at an actual connected air Fan. Native
1006W at1kg/s adds1K, with a massless named boundary exchange equal to applied
watts times duration and balanced global energy. It is not an inferred fan model.
Mechanism DTOs are included in actual module252a2a2c. B owns current browser
proof; native evidence does not imply all56 scenarios have browser acceptance.

`verification/followups/apar-physical-matrix/report.json` records all56 actual
healthy/fault cases and hashes. `projects/` retains every authored source graph
input; `cases/*.json.gz` retains each complete request, semantic result, discovered
bindings, true thermal nodes, measured values, commanded/actual positions and
all28 rule outcomes. `scripts/record-apar-physical-matrix.py` refuses absent rules,
semantic findings, unbound channels, failed target outcomes or conservation errors.

Rules1–27 use executable standard Constant blocks to establish controlled command
operating scenarios, including deliberately forced-output command-source faults.
These are actual Program outputs that drive the physical equations, not replacement
APAR series. They are not all closed-loop PI saturation tests. Rule28 instead
compares the commissioned real PI loop with an untuned P loop at gain10, both
using actual feedback from the same thermal plant. All cited5400s startup,3600s
steady-mode and rule timings remain unchanged; rule28 retains its documented
rolling-hour transition behavior. Fifteen-second EWMA weight is explicitly
rescaled to the cited60s cadence. Native semantic+physical gates:
`a16-apar-physical-matrix-semantic-native.log`54cases and
`a16-apar-instability-semantic-native.log`2cases. A false target expression does
not label a whole plant healthy; all other rule outcomes remain visible.

Independent oracle evidence: `verification/followups/apar-physical-external/`
replays every archived case, deduplicating only exact project hashes into15unique
source graphs. Each uses the full pinned TopBraid AF schedule and constraints;
Apache Jena independently checks constraints on the recorded expanded model.
Both reject the invalid-Fan negative control. This is independent constraint
validation, not a second independent AF implementation. The reusable
`scripts/check-physical-apar-oracle.py` is wired into conformance CI.
