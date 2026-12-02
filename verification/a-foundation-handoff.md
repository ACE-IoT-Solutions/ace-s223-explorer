> Historical first-batch record. Current generator and physical-model evidence is in [a-generator-handoff.md](a-generator-handoff.md).

# Workstream A — first implementation handoff

This is a partial foundation batch, not completion of workstream A or the portal.

## Current verified results

- `cargo test --workspace --locked`: 10 native tests pass (2 Modelica, 4 project model, 2 RDF, 2 WASM wrapper tests).
- `RUSTC="$(rustup which --toolchain 1.85.0 rustc)" cargo check --workspace --locked`: passes, proving current native workspace MSRV compatibility.
- `RUSTC="$(rustup which rustc)" cargo check --workspace --target wasm32-unknown-unknown --locked`: passes.
- `cargo fmt --all --check` and `python3 scripts/check-core-dependencies.py`: pass.
- `scripts/build-wasm.sh` produces real release module in `web/pkg`.
- `node scripts/check-wasm.mjs`: actual WebAssembly fixture compilation, invalid input guards, migration envelope and native RDF parity pass. Measurements are in `wasm-runtime.json`; current module is 609676 bytes raw / 220513 gzip. This module does **not** bundle/execute the full ontology validator; its size cannot establish the final A0 budget.
- `uv run --with jsonschema python` using Draft202012Validator: reference JSON fixture passes checked-in v1 schema.

## Stable browser handoff

`contracts/api.md`, `contracts/pid-project-v1.schema.json`, `examples/single-duct-vav.json`, and exported `s223-wasm` functions define the initial browser contract. Model fields include canvas layout/routes, properties/sensors/function-block bindings and Brick presentation containers. Browser functions return JSON strings; semanticConformance remains `unproven`. CLI emits compiled reference at `reference-project.ttl` for independent oracle use.

## Incomplete work and known risks

- A0/A4: `s223-shacl` is a coverage inventory with zero implemented constraints/rules. Full ontology/reference conformance, official rule inference and runtime validation/performance remain required.
- A1: foundation smoke tests prove Turtle/JSON-LD/SPARQL on representative input; exhaustive blank-node/datatype/named-graph interchange tests remain.
- A2/A3: typed structures/catalog/project structural validation exist; compiler is preliminary. It currently does not emit complete media, quantity/unit/value, system, FunctionBlock/control bindings or complete equipment semantics needed by official validation. Port resource ID concatenation with `.port.` must be hardened against collision with other allowed local entity IDs.
- A3/A10: TypeScript generation/drift checks and actual historical migration fixtures remain; v1 normalization and future-version rejection currently exist.
- A5/A6/A7/A8/A9: Brick graph derivation, generated graphics, FDD, topology-to-CDL and plant simulation are not implemented. A bounded `cdl-modelica` writer exists, but no OpenModelica parser proof or end-to-end CDL integration yet.
- A11: initial CLI and local verification scripts exist; CI, full conformance corpus, final budgets, release documentation remain.

The NO-GO is an implementation gap to resolve, not authorization to narrow the goal. Downstream UI must display structural checks honestly and avoid claiming official SHACL conformance.
