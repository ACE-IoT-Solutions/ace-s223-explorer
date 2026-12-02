# Modelica writer verification

This records the initial standalone writer stage. The later integrated
[production handoff](a4-production.md) and [syntax check](a4-modelica.log)
supersede its original integration gate.

`crates/cdl-modelica` uses the published `cdl-model = 0.1.2` contract.

Verified:
- `cargo test -p cdl-modelica`: two tests pass, covering an emitted connected composite and rejection of identifier injection / unsupported expressions / NaN.
- `RUSTC="$(rustup which rustc)" cargo check -p cdl-modelica --target wasm32-unknown-unknown`: passes.

Supported: scalar Real/Integer/Boolean connectors, scalar literal parameters, named composite/standard elementary instances and connections. String parameters are escaped. Local composites are emitted with unqualified names and root class defines the entry.

Explicitly rejected: unsupported arrays, expressions, enumeration values, extension classes, instance interface overrides, root parameter assignments, duplicate lowered class names and invalid identifiers.

At this initial stage, generated S223/CDL integration was unverified and A8 was
incomplete. The later production pipeline verifies graph-derived bindings,
published CDL execution, CXF round-trip, and Modelica syntax with pymoca 0.9.3.
OpenModelica simulation, full Modelica semantics, and external Buildings-library
resolution/execution remain outside the evidence; no `omc` executable is present.
