# A4 production semantic engine handoff

Production SHACL integration is implemented and verified. The declared Rust 1.85
baseline is preserved. [A0 verdict](a0-feasibility.md),
[profile contract](../contracts/semantic-validation.md), and
[updated A plan](../docs/plans/01-rust-crates.md) define scope and remaining work.

## Verified behavior

- All pinned ontology/import documents are loaded offline. The complete production
  source graph is isomorphic to Jena's independent raw Turtle/RDFXML union:
  [141,904 exact triples](production-closure-jena-native-comparison.json).
- Unfiltered official/imported constraints and AF rules run in ontology-readable
  model-focus Union mode. Preparation is cached. Reports preserve all severities,
  including warnings/info, plus complete focus/path/value/component/message RDF.
- Asserted, inferred, model and report graphs remain separate. Generators and
  simulation consume the validated compact model graph. Ontology metadata is not
  copied wholesale into user exports.
- Inferred Turtle exports recover an editable project only after exact supported
  source-projection closure verification. Extra/arbitrary RDF remains preserved
  read-only. Schema-valid invalid JSON drafts remain editable for repair.
- Named datasets preserve terms through TriG/JSON-LD; semantic validation rejects
  unsupported named-graph input explicitly. JSON-LD-to-Turtle CLI conversion rejects
  named-statement loss. Numeric lexical terms and cardinality survive actual WASM
  import; the former Store-canonicalization defect is fixed.
- Implicit SHACL class targets participate in applicability. A lone incomplete AHU
  returns real findings and applicable=true; arbitrary opaque RDF does not become
  a validated building model just because its report is empty.
- Strict unsupported features and inference exhaustion fail explicitly. Bounds are
  128 passes/100,000 new triples, with finite 300-triple and nonconverging-rule tests.
- UI shows report scope and separate authored/inferred/report downloads. Read-only
  graphs can run semantic validation. Property/sensor/function findings focus their
  owning editor entity. Graphics retain endpoints, negative coordinates and text
  bounds, and multi-typed RDF cannot duplicate symbols or arbitrarily select Brick
  identities.

## Contracts and verification

WASM adds `validate_turtle` and semantic fields to compilation, import, artifacts
and simulation. Rust-derived [semantic types](../contracts/semantic-generated.ts)
are part of the drift gate. `validate_project` retains its diagnostics-array API.
`conforms` is exact all-severity SHACL conformance; generator usability separately
requires complete/applicable/no violation. Warning-only models retain findings.
CLI validation exits 1 for nonconformance, compile/generate use the usability
policy, and operational failures exit 2. Error envelopes use `incomplete`.

The immutable current assertion snapshot is
[portal-reference-production-4beb8ae7cbf8.ttl](corpus/portal-reference-production-4beb8ae7cbf8.ttl),
SHA-256 `4beb8ae7cbf89dd892f60749be0842243b73053fbf88eff6e3d5ab868520f22e`.
The adjacent manifest pins its unchanged source project and ontology. New TopBraid
validation gives zero findings; all 238 inferred triples match. The published VAV
has 44 exact inferred triples and eleven findings matching independent pySHACL:
[a4 reference inference](a4-reference-inference-comparison.json),
[reference findings](a4-reference-findings-comparison.json),
[published inference](a4-published-inference-comparison.json),
[published findings](a4-published-findings-comparison.json).

Reproduce the main gates:

```sh
RUSTUP_TOOLCHAIN=1.85.0 scripts/check-rust.sh
RUSTUP_TOOLCHAIN=1.85.0 scripts/build-wasm.sh
node scripts/check-wasm.mjs
npm --prefix web test
npm --prefix web run build
cd web
npx playwright test
npx playwright test --config playwright.production.config.ts
```

`check-rust.sh` sets explicit RUSTC/RUSTDOC/PATH and runs 71 native tests, type drift,
format, twelve-package boundaries and WASM target checks. `rustup run ... cargo`
alone is insufficient on this host because child rustc otherwise resolves Homebrew;
the final [explicit-compiler gate log](a4-rust-gates.log) supersedes earlier logs.
The actual [packaged module](a4-wasm-build.log) also uses explicit Rust 1.85 paths.
Upstream compatibility evidence and licenses remain in [vendor](../vendor/README.md).

Runtime/size evidence is machine-readable:
[Node WASM](a4-wasm-runtime.json), [production Chromium worker](a4-browser-runtime.json),
[native release CLI](a4-native-runtime.json). All measured reference validations
meet 2 seconds, and combined gzip is below 10 MiB. Browser suites pass 18 development
and 14 production flows. Fourteen web unit tests pass. [Modelica syntax](a4-modelica.log)
passes pymoca 0.9.3; external Buildings-library resolution/execution is not claimed.

## Exact remaining A9 acceptance

The current physical solver is a faithful conservative two-stream AHU plus one CHW
ring, with finite-volume air/water states, signed coil exchange, real valve command
binding and published CDL feedback. It still rejects branching/multiple circuits.
That does **not** complete the original composable-network requirement. Next batch:

1. Extract a general medium-specific directed network from graph connectivity and
   assembly mapsTo aliases. Support split/merge junctions and parallel paths composed
   of supported equipment; preserve renamed IDs and graph-only topology derivation.
2. Define explicit educational flow boundary/split assumptions and authoritative Rust
   parameters for branches/equipment where the current global ratings are insufficient.
   Solve mass continuity at each junction; diagnose genuinely inconsistent or
   underdetermined boundary conditions instead of accepting fabricated flows.
3. Derive lumped air **and water** advection/storage equations per physical volume,
   with mass-weighted mixing at merges, signed shared coil heat, and all outgoing
   capacity rates/UA terms included in stability bounds. Report per-fluid and combined
   balances, including explicit reservoir/zone boundary energy.
4. Bind each supported coil/valve/controller path to actual properties and execute
   the corresponding published CDL instance. Multiple branches must not silently use
   the first function block or reference ID. Unsupported components still diagnose.
5. Prove at least one parallel air split/merge and one branched water/parallel-coil
   topology, branch additions/removals/volume changes altering meaningful dynamics,
   valve redistribution/zero-flow behavior, warm-water reversal, stiff bounded cases,
   renamed/permuted IDs, and local/global mass and energy conservation.
6. Preserve legacy reference request behavior and generated TS contracts. Run actual
   native/WASM branched closed-loop parity and show supported branched simulation in
   the portal. Update physical scope, assumptions and C lessons/labs accordingly.

Final C content review, release-wide CI execution and publication remain root-owned.
No commit, push or external deployment was performed in this batch.
