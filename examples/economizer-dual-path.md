# Dual-path AHU with economizer relief

`economizer-dual-path.json` is a physical air-handling assembly with a return
split, recirculation path and relief outlet. Its runtime teaching inputs are in
`economizer-simulation-request.json`; they are separate from the RDF model.

The supplied case prescribes 1 kg/s supply throughflow, 0.2 kg/s outdoor inflow,
0.2 kg/s relief outflow and 0.8 kg/s return recirculation. The return split uses
0.8/0.2 weights and the served DomainSpace has zero net external mass exchange.
These explicit constraints resolve the circulating network; a default source
flow alone does not determine its internal circulation. They are scenario inputs,
not inferred equipment ratings or measured building conditions.

Run the native CLI:

```sh
cargo run --release --locked -p s223-cli -- simulate-project examples/economizer-dual-path.json examples/economizer-simulation-request.json
```

In the portal, load **Dual-path economizer**, open **Generated**, and run the
simulation. The example selects its matching request. **Advanced simulation
request** shows all inputs; **Latest node temperatures and edge flows** and
**Named boundary exchanges** expose the resolved paths. Successful editable-model
inputs are saved with the project identity and restored after reload.

The 1800-second case has 121 reported samples. The native/WASM checker compares
the complete trace and bound series, verifies all explicit branch flows and mass
exchanges, and requires conservation residuals below its stated tolerance:

```sh
node scripts/check-economizer-wasm.mjs
```

The heating and chilled-water plant examples contain Boiler/Chiller equipment
without supported physical source models. The checker requires named
`UnsupportedPhysicalEquipment` diagnostics for those actual components rather
than accepting an ambiguous flow error or silently simulating them.

The prescribed case does not establish setpoint reachability, calibrated
performance, outdoor-air control commissioning or Guideline 36 compliance.
