# Branched air and water assumptions

The authored air paths carry one total1kg/s supply, split equally:0.5kg/s at
`fan`,0.5kg/s at `fan-2`, and1kg/s at their downstream `air-merge`. These are
explicit rated-flow assumptions in `branched-simulation-request.json`, not
flows derived from fan speed or pressure. Equal splitter weights express the
same branch division; the merged flow is not an additional supply stream.

The request injects0.25kg/s outdoor air and removes0.25kg/s at the prescribed
zone boundary, giving25% fresh air and conservative recirculation. It declares
local coil volumes, different coil UA/Cmin ratios and an ideal water-pump rating.
The two separate standard PID blocks operate their actual water valves.

`supply-temp` is measured at the actual `fan:air-out` ConnectionPoint and
`branch-2-temp` at `fan-2:air-out`. Each observation reads its corresponding
physical fan-node temperature. The native/WASM gate checks both measurement
identities, independent commands, equal air splits, merged flow, local-volume
response and every node/global mass and energy ledger.
