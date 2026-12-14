# Native canvas routing / container-port fix checkpoint

Actual served-browser checks used http://127.0.0.1:5173/#editor and WebAssembly SHA256 `71a701774b7b7034901da35b7522aa12471e1626c60719ddcb15fa2d1ae3e7e6`. Parsed engine protocol: schema `pid-project-v1`, revision `2`, project contract fingerprint `b074efa5fd4998b0`. The handshake detects the previously stale parser before operations; the module itself accepts the current semanticRole schema. A schema fingerprint is not an implementation-version guarantee; the SHA identifies this exact implementation.

## Verified user-visible fixes

- Active Editor uses Rust-derived NativeCanvas geometry and orthogonal routes. The browser draws native point arrays without recomputing routing or port positions.
- Exact known portal-authored legacy default routes migrate on saved-session restore, preserving node poses and genuinely edited/custom waypoints. New default example routes are automatic.
- Reference saved session: 11/11 routes remain nonempty and orthogonal, 22/22 endpoints attached, zero native route diagnostics, at 45/100/180% zoom with pan and fractional Valve drags. Frame height and width changes update hydronic bottom ports / air side ports on the current border. Undo/redo retains attachment.
- Branched saved session: 21/21 nonempty orthogonal routes, 42/42 attached endpoints, zero native route diagnostics. All saved positions retained; three exact old demo route signatures cleared; a waypoint changed by 0.125 survives unchanged.
- Brick overlays persist through native preview, commit, asynchronous regeneration, undo, and redo, with no observed overlay gaps. The overlay geometry follows the same current native bounds.
- Grid rasterization reaches all four viewport corners through pan, zoom, resize; pattern and world camera matrices agree.
- An exceptional blocked-route status now floats over the canvas, preventing a status insertion from resizing the SVG and changing pointer coordinates mid-gesture. It is not used to replace successful automatic default routing.

## Reproduce / evidence

Start a local Vite server. Run `node scripts/verify-native-canvas.mjs` and `node scripts/verify-native-branch.mjs`; optionally set `S223_PREVIEW_URL`. These read the pinned pre-fix committed demo sessions, exercise the actual served browser and current module, and produce:

- `b-native-saved-session-proof.json`, `b-native-saved-session-routes.png`
- `b-native-branch-saved-session-proof.json`, `b-native-branch-saved-session.png`
- `b-native-overlay-grid-browser.log`: the existing Brick/grid Playwright regressions migrated to the active NativeCanvas; both pass.
- `b-saved-routing-native.log`: 28 focused native editor tests pass.

`npm run build` passes (type checking + actual Vite production bundling). Fourteen focused protocol/public-asset/guard tests pass. No full development/production suite is claimed for this checkpoint: broader B10–B16 work and migration of older browser selectors remain open in `b-followups.md`. Independent Generated P&ID is RDF-derived and owned by root; exact editor/generated coordinates are explicitly superseded by the user's newer requirement.

No receiver changes, commits, pushes or deployment. No coordinator-owned servers remain on 4173/4174. The pre-existing user Vite process on 5173 remains available. Rust compiler slot released; shared `web/pkg` must only be rebuilt at a coordinated source freeze.
