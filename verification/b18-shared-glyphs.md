# Shared native glyph checkpoint

The neutral48×32 mark library in `crates/s223-model/src/glyphs` is consumed by editor equipment cards and independently laid-out RDF-generated P&ID. Editor body154×94 and port geometry are unchanged. Separate mark families include three-way/two-way valves, heating/cooling coils, air/hydronic heat exchangers, electrical motor/generator/battery/breaker/meter/converter, fan/pump, thermal plant and terminal equipment. Remaining appliances retain a generic mark; no complete construction-symbol certification is claimed.

`pid_model::instrument_labels` derives measurement codes from the actual observed Property, resolves Sensor reading aliases for registered PID measured-input joins, and assigns deterministic presentation loop ordinals. Unknown generic Sensor marks use X; arithmetic Functions do not become controllers. These labels are generated presentation, not asserted installed instrument tags. Native fields are `Symbol.instrumentTag`, `Symbol.measurementCode`, and `EditorControlNode.instrumentTag`.

Verification at the native checkpoint:

- `b18-glyph-model-native.log`:2 tests pass, including wide vs narrow glyph-width fitting, valve/coil/electrical distinctions and unknown classification.
- `b18-instrument-labels-native.log`:actual primarySensor/PID loop join passes with a distinct reading alias; changing actual Property quantity kind changes the code.
- `b18-glyph-editor-native.log`:escaped SVG/card mark test passes.
- `b18-glyph-graphics-native.log`:29 graphics tests pass, including independent layout and original resource identities, physical frames, exact measurement leaders and routing.

The actual WASM module, generated contracts and browser visual/font checks still require the next coordinated source freeze/build. This document is native checkpoint evidence only. The primary glyph convention and ISA source attribution are in `contracts/engineering-glyphs.md`.

The final native graphics pass is30/30 (`b18-glyph-graphics-final-native.log`): the added test serializes standards-only default Turtle, regenerates from that graph, verifies actual Temperature measurement code and TT loop, and joins the corresponding registered PID TIC loop. Sensor bubbles render function letters and ordinal on two lines. `b18-simulation-unit-label-native.log` separately verifies the new native trace unit-label metadata on a real branched simulation. Actual new-module/browser proof is still pending.

Final mechanical editor/artifact exports succeeded (`b18-editor-type-export.log`, `b18-artifact-type-export.log`). Model glyph tests2/2 pass again in `b18-glyph-model-final-native.log`. Native56 physical scenarios were reexecuted after adding trace unit labels; `verification/followups/apar-physical-matrix-unit-label` retains the new full traces while the original252 corpus is untouched. `previous-native-equivalence.json` proves exact full trace/all rule outcomes after removing only the new display metadata, identical source project hashes and RDF-isomorphic semantic output. New actual-module full-result replay remains required; the comparator should receive `APAR_PHYSICAL_EVIDENCE=verification/followups/apar-physical-matrix-unit-label`.

Actual physical Controller hosts now receive their PID loop bubbles; an AHU hosting a Function remains an AHU. A unique PID renders its actual measurement-derived TIC/ordinal. A mixed/multiple PID host renders an explicitly documented IC×N product summary with every exact Function IRI and label in `controllerLoops` and accessible SVG title. This summary is not an ISA loop tag. Graphics32/32 pass (`b18-controller-glyphs-native.log`), including pure-Turtle actual Controller→executes facts, mixed Temperature/Pressure loops and no arbitrary first tag. Native project/scene/SVG evidence is in `verification/followups/b18-controller-glyphs`; actual module/browser validation remains pending.
