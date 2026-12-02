# Rust/WASM generated-artifact API

All functions are synchronous Rust operations behind the web worker; arguments and return values
are UTF-8 JSON strings. The browser renders outputs and handles files/presentation. It does not
reimplement graph compilation, template selection, fault evaluation, controls or physics.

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
