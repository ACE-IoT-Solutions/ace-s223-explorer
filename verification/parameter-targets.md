# Final network parameter target correction

Source is frozen. Explicit Rust1.85 gates pass104 workspace tests, including7 new
public parameter-target regressions, formatting, generated type drift, dependency
boundaries and the full WASM target check. See `parameter-rust.log` and
`parameter-targets.json`. Root owns the final packaged-module/proof refresh.

`network_runtime/parameters.rs` validates targets before per-medium solver filtering:
known AIR connections for split weights, known WATER connections for resistances,
WATER pump nodes for heads/ratings, AIR nodes for throughflow anchors, and actual
fluid nodes for boundary rates. Unknown IDs, wrong media/roles, unsupported
qualifiers and duplicate raw/qualified node aliases produce targeted diagnostics.
Qualified pump ratings are honored without an automatically inserted raw default
silently changing them. Existing dual-medium qualification remains enforced.

Removed obsolete water entries `split-to-valve-a` and `split-to-valve-b` from the
AIR split-weight preset. New request SHA256:
`992700990add950a68612996d93712c3ec05ce22005b8c27e948d429afb702f0`.
Project assertions and physical equations are unchanged. Rust field documentation
and generated TypeScript now state air-only split weights and water-only resistance.

The tests preserve accepted air splitting, qualified pump overrides, both-fluid
boundary injections and local mass balance. With air/return40°C and water6°C,
zero-UA water-source injection keeps every water node6°C; this proves water sources
use chilledWaterC rather than the unrelated returnAirC fallback.

Root refresh commands remain the existing locked WASM build, check-wasm,
check-branched-wasm, all three published models/exact reference comparisons and
browser proof gates. No frontend, hosting, publication or new physics work was
performed in this correction.
