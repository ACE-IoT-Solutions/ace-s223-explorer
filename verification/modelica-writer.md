# Modelica writer verification

`crates/cdl-modelica` uses the published `cdl-model = 0.1.2` contract.

Verified:
- `cargo test -p cdl-modelica`: two tests pass, covering an emitted connected composite and rejection of identifier injection / unsupported expressions / NaN.
- `RUSTC="$(rustup which rustc)" cargo check -p cdl-modelica --target wasm32-unknown-unknown`: passes.

Supported: scalar Real/Integer/Boolean connectors, scalar literal parameters, named composite/standard elementary instances and connections. String parameters are escaped. Local composites are emitted with unqualified names and root class defines the entry.

Explicitly rejected: unsupported arrays, expressions, enumeration values, extension classes, instance interface overrides, root parameter assignments, duplicate lowered class names and invalid identifiers.

Not proven: OpenModelica parsing/simulation (no `omc` executable available), full Modelica semantics, generated S223/CDL integration. Consequently A8 remains incomplete.
