# APAR runtime minimums from the actual source controller

The full AHU source model no longer supplies APAR with copied commissioning
fractions. Its `GeneratedControlSource.output_properties` records explicitly
identify three producer-backed roles. The generic native writer emits these
associations as `APP.runtimeParameterFor` and `APP.runtimeParameterOwner` in
named application metadata. They remain distinct from finite, model-authored
`APP.parameterFor` design constants and preserve resource identity under RDF
renaming.

APAR exposes `usesRuntimeParameters` and typed `parameterBindings`. At every
aligned observation timestamp it reads:

- the source `ecoCon.yOutDam_min` position for damper normalization;
- `VEffAirOut_flow_min`, converted to m³/s;
- actual total supply airflow, converted to m³/s.

The minimum outdoor fraction is the required outdoor flow divided by the actual
positive supply flow at that timestamp. There is no invented flow floor,
interpolation, numeric copy or fixed fallback for declared runtime context.
Missing or ambiguous bindings cannot switch the evaluation back to stale
commissioning values. Legacy fixed profiles retain their explicit model values
and commissioning context.

Missing outdoor-flow evidence resets only APAR fraction rules 2/18. Missing
minimum-damper evidence prevents canonical operating-mode classification and
steady-mode timing, so affected rules remain Unknown. Published timing policy
is preserved; no new fan-only steady-state window is introduced.

`evaluate_apar_from_graph` now uses caller instances only to select an exact,
unambiguous native handler/location. It rebuilds bindings and model values from
the current projected RDF and restores original resource IRIs. Old or corrupted
client bindings cannot reintroduce `0.2` or substitute measurement Properties.
Unknown/ambiguous selections receive a diagnostic with actual model targets.
The standalone explicit-frame evaluation API remains available.

Analytics manifests and consumer lineage include the three real target
Properties. Runtime-role changes are part of the exact FDD cache key; swapping
or removing only those associations refreshes analytics without invalidating
physical HMI or Brick projections. Generated implementation outputs do not
receive physical-Sensor repair recipes when their source producer is missing.

Evidence:

- `dynamic-apar-tests.log`: 31 FDD tests pass, including aligned target changes
  causing the expected fraction fault, missing/zero supply evidence affecting
  only 2/18, missing minimum-position steady-state evidence, and no fallback
  when declared runtime bindings are unavailable.
- `dynamic-apar-cache-tests.log`: role swap/removal changes only the analytics
  binding cache; the original exact input reuses its own prior result.
- `dynamic-apar-actual-tests.log` and
  `g36/dynamic-minimum-actual-analytics.json`: the actual full-source four-hour
  physical run provides all three target series and source lineage. Healthy
  outcomes are 10 Applicable and 18 NotApplicable, with no APAR fault. A missing
  actual supply-flow series leaves the other 26 rules unchanged. A corrupted
  client instance is replaced by current native graph bindings.
- The actual receipt includes all 13 APAR input/target series, along with the
  native instances, parameters, evaluation and semantic report. Its companion
  cold-run receipt retains actual heating-coil energy evidence.
- Generated artifact contracts include `AparParameter`, `parameterBindings` and
  `usesRuntimeParameters`; B28 displays source-driven fields without editable
  fixed overrides. G36 AFDD consumes the same source roles in its own workstream.

These checks demonstrate the declared educational plant and source model.
They do not imply installed-system calibration or human approval of the APAR
paper comparison, which remains separately tracked.
