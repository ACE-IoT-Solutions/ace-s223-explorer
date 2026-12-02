# A9 general-network source handoff

**Source and generated contracts frozen.** Root's explicit Rust 1.85 gate passes
97 workspace tests, formatting, dependency direction, type drift and the WASM
workspace target (`release-rust.log`). Focused simulator correctness has 35 passing
tests (`a9-correctness-tests.log`). Final actual branch/browser/Modelica acceptance
is being executed by root; do not substitute this native evidence for those gates.

## Implemented scope

The same general engine handles legacy requests and explicit network requests.
There is no serial-reference dispatch. Supported component graphs can split,
merge, contain cycles with declared drivers, and form multiple AHU/zone/pump
circuits. Unknown components, contradictory data and missing physical assumptions
remain targeted diagnostics, not fabricated trajectories.

- Graph extraction verifies all supported connection facts, endpoint role/medium,
  component classes and recursive assembly mapsTo aliases. Graph-only extra
  endpoints/connections are rejected rather than ignored. Measurements resolve
  official observation facts and actual mapped boundaries. An AHU supply measurement
  reads its supply node, not a downstream VAV cell; ambiguous dual-medium locations
  require disambiguation.
- Air uses signed source/sink rates, prescribed throughflow anchors and relative
  outgoing split weights. The legacy adapter resolves each AHU's served DomainSpace
  and supply boundary, respecting supply-rate overrides when deriving outdoor and
  exhaust fractions. Shared/multi-zone ambiguity requires explicit boundary rates.
- Water solves nodal continuity with `q=g*(p_from-p_to+head)`. Relative resistance
  defaults to1, valve commands scale incident conductance, and closed conductance
  is exactly zero. All-open rated circulation calibrates an ideal head; multiple
  drivers need sufficient compatible rating/head anchors. These are relative
  teaching coefficients, not inferred pressure-loss curves or mechanical power.
- Finite-volume advection uses actual upstream states for signed flow. Coils share
  the same signed heat with opposite fluid signs. Substep bounds include the SUM
  of actual outgoing capacity rates, boundary sinks and every incident UA at each
  fluid node. A regression with equal advection/UA losses catches taking their
  maxima separately.
- Every declared DomainSpace is held at prescribed return temperature; ideal water
  reservoirs are held at chilled-water temperature. Both have zero storage and
  named balancing energy. Their mass/energy ledgers remain present even without
  a net external-mass map entry. Positive volume overrides at held boundaries fail.
- Every bound property has its actual sample values and unit metadata. Separate
  controller instances command their actual valves; conflicting multiple commands
  to one valve diagnose. Non-Real/nonfinite CDL output diagnoses rather than0.
  Open-loop well-posed networks do not require a fabricated Function.
- Per-node storage, advection, coupling and boundary terms are independently
  accumulated. Legacy mass/enthalpy summaries use actual edge/substep integrals,
  not final temperature times mass or algebraically manufactured mixer residuals.
  Sorted airPath/waterPath are node inventories; singular IDs are empty when
  ambiguous. Summary labels explicitly identify boundary aggregates/node means,
  or null when a legacy quantity is not applicable.

## Reference and user-facing changes

Built-in project `examples/branched-air-water.json` has parallel AIR and WATER coil
branches, distinct fans/sensors/controllers/valves, and shared split/merge nodes.
Its preset is `examples/branched-simulation-request.json`. Final reachable setpoints
are22/24°C. The former dynamic-zone draft needed lower setpoints; those interim
values are not the final model basis.

The final immutable asserted graph is
`corpus/portal-branched-network-fa44cbf27131.ttl`, SHA256
`fa44cbf2713143e419067db0e8b60170ab292702f066ee3c868244e1b75052c5`.
Independent full-source TopBraid/Jena validation gives428 inferred triples, zero
findings, conforms=true in1.665s (`branched-network-final-topbraid/`). Earlier9bef
artifacts are historical and unchanged.

The portal loads the branched project AND its request preset from editor/generated
buttons. It has typed keyed numeric controls for local flow/volume/coil/head inputs,
actual per-property traces, node temperatures/edge flows, local ledgers and named
boundary exchanges. Each spark shows its individual scale, range/units and time
extent. New prose/table body is16px and compact labels/code14px. Updated application
basis is `web/public/model-basis.html`; no TypeScript solver was introduced.

Exact native capability scope:
`graph-derived-branched-air-water-networks-with-explicit-flow-and-thermal-boundaries`.
Rust-derived types and `contracts/runtime-api.md` describe the maps and summaries.
Root owns final public capability/llms metadata and C's bank3/review integration.

## Remaining root acceptance commands

```sh
RUSTUP_TOOLCHAIN=1.85.0 scripts/check-rust.sh
RUSTUP_TOOLCHAIN=1.85.0 scripts/build-wasm.sh
node scripts/check-wasm.mjs
node scripts/check-branched-wasm.mjs > verification/a9-wasm-parity.json
node scripts/check-published-models.mjs
.venv/bin/python scripts/check-reference-equivalence.py
uv run --with pymoca==0.9.3 python scripts/check-modelica.py
uv run --with pymoca==0.9.3 python scripts/check-modelica.py examples/branched-air-water.json
npm --prefix web test
npm --prefix web run build
cd web
npx playwright test
npx playwright test --config playwright.production.config.ts
```

The branch parity script saves `a9-branched-inferred.ttl`/`a9-branched-report.ttl`.
Compare them against `branched-network-final-topbraid/{inferred,report}.ttl` using
`compare_rdf_graphs.py` and `compare_shacl_findings.py` with recorded output paths.
It checks every property/node/edge/controller sample against explicit1.85 native,
real source series, ledgers, volume mutation and two actual control artifacts.
The Modelica checker accepts an optional project path and verifies independent
syntax plus unique controller instances/bindings; external Buildings-library
resolution/execution is not claimed.

`web/tests/browser/branched.spec.ts` is included in production. It loads/runs the
branched example, verifies distinct actual traces, edits a node volume and checks
changed dynamics, expands ledgers at390px, checks page overflow/fonts and axe, and
writes `a9-branched-network.png`. Its source is ready; actual pass evidence belongs
to root's refreshed module/browser run.

Root's newly built module passes the existing reference gate:15,888,844 raw /
3,407,395 gzip bytes, cold1017ms/warm303ms, native parity true. Final branch/public
model/browser results must be linked before marking A9's release acceptance done.
No external publication, commit or push was performed by this workstream.
