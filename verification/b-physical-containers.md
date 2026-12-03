# Physical containers and persistent Brick overlays

The default AHU is actual `s223:AirHandlingUnit` equipment. Its eight directly
contained components appear within a physical frame; the separate VAV equipment
frame contains its damper. The original aggregate cards are hidden, and selecting
a frame opens the corresponding Equipment inspector. Logical Systems remain a
separate feature, verified using `examples/system-only-air-handler.json`.

## Implementation

- Draft physical geometry follows authored `containedIn` and `mapsTo` associations.
  Physical and logical frames retain distinct kinds and actual owner IDs. Rust
  remains authoritative for RDF, validation, native scenes, and simulation.
- Frame ports preserve the aggregate's actual connection-point identities. Dashed
  continuations end at visible mapped leaf ports. Crossing edges follow the entire
  explicit alias chain, including intermediate hidden assemblies; internal edges
  retain member endpoints. Nested frame bounds include their contained frames.
- Header drag, arrow keys, and Layout X/Y edits translate the aggregate and every
  transitive component once, with one undo entry. Internal route waypoints move
  once; external waypoints remain fixed. Layout fields display the derived frame
  position. The camera remains stable during movement; Fit and import/example
  actions calculate a new viewport. This fixes a measured 3.56 px shift of an
  unrelated node caused by automatic refitting after a container drag.
- The Equipment inspector can author direct physical containment and immediate
  parent port mappings. Choices use the Rust catalog labels and compatible port
  medium/direction. Changing containment clears incompatible mappings while
  preserving explicit connections, properties, and controls. Imported invalid
  references remain removable. Parent/child choices avoid new containment cycles.
- Brick mode retains its last valid projection while the revision-guarded Rust
  generator refreshes, with an explicit status. Overlay geometry follows the
  current draft. Project changes, undo, and redo request a fresh projection;
  asynchronous responses do not change the selected mode.
- Actual generated physical graphics retain the AHU's measured-temperature and
  setpoint bindings. Both header readings match their property/owner/unit series
  and remain clear of one another and the first contained damper glyph.

## Verification

- `physical-web-units.log`: **33/33** unit checks pass.
- `physical-web-build.log`: TypeScript/Vue and Vite build pass. Root owns the final
  receiver-configured production build; this local build has no remote endpoint.
- Quiz review checks pass for all **93** questions, bank 5.
- `physical-focused.log`: **10/10** focused physical, logical System, and Brick
  flows pass; the additional native physical graphic overlap check also passes.
- `physical-web-development.log`: **40/40** actual Chromium development flows pass
  against the rebuilt WASM and final physical reference. This includes existing
  port attachment, four-port coil, grid, import/export, accessibility, generation,
  physical simulation, learning, and quiz delivery regressions.
- The Brick regression observes DOM continuity during drag, release, regeneration,
  undo, and redo. Restoring the old artifact-null render gate produces **9 overlay
  disappearance observations** and fails (`brick-overlay-negative-control.log`).
  The retained projection produces no gaps and passes (`brick-overlay-fixed.log`).
- The physical authoring browser case exercises real checkbox and mapsTo changes,
  preserves semantic records, and proves keyboard/coordinate subtree movement.
  The nested alias case changes only an in-memory imported project and verifies
  outer versus inner frame attachment without changing serialized endpoints.
- `physical-visual-checks.json`: selected Equipment inspector has no automated
  WCAG A/AA violations; actual generated scene contains two physical frames and
  AHU header readings **19.95 °C** and **13 °C** from simulation.
- Visuals: `physical-editor.png` (1920 px overview),
  `physical-container-detail.png`, and `physical-generated-live-header.png`.
  The pipe routing in these captures uses root's approved interior c7 hint.

All authored source files remain below 500 lines. No Rust, fixtures, receiver,
workflow, or deployment changes were made by this web batch. Fixture/model and
module proofs are owned by root; the physical defaults infer 236/reference and
428/branch triples with zero semantic findings. Production browser verification,
cold performance, publishing, and final audit remain root's release gates.

Final release: 39 production and 39 hosted browser checks passed; see
[release evidence](release.md), including the separate core startup timing failure.
