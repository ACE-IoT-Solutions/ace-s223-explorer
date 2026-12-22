# Shared CDL 0.1.2 package acceptance — December 22, 2026

Both diagram packages are pinned to the published npm 0.1.2 release; the inspector
remains 0.1.0. npm integrity hashes and clean upstream source commit
`8c4484c6022325868b9bcc9fbeff9524220fab16` are captured in `review.json`.
No copied renderer or local wire-routing override is introduced.

`check-crossings.mjs` server-renders the actual installed Vue `WireLayer`, renders
it in Chromium, captures a full-page screenshot, then samples screenshot pixels.
It does not infer a pass from SVG attributes. All 24 expected blended-color samples
pass in dark and light themes. Cases cover differently typed crossings,
overlapping branches of one source, nearby crossings and multiple viewer instances.
The same executable against separately installed npm 0.1.1 packages fails 12 of
24 samples, detecting the erased through-wire behavior. Its expected failing
result and images are preserved as the negative control.

Run the current pixel check with:

```sh
node verification/shared-cdl-0.1.2-2026-12-22/check-crossings.mjs
```

For a historical-package control, install the exact old packages and the same Vue
version in a separate disposable prefix, then set `S223_CDL_PACKAGE_ROOT` to it.
`S223_CDL_VISUAL_OUTPUT` chooses a new output folder; preserved captures should not
be overwritten. The fixture inputs and exact SHA-256 are retained.

All 80 frontend tests pass. Existing application browser acceptance passes five
cases at root and five at `/ace-s223-explorer/`: exported CXF selection/camera,
generated-source navigation and exact Property/Function provenance, Validation
navigation/receipt hashes/links, both themes/narrow screens and unavailable-evidence
behavior. Post-packaging Validation checks pass three cases at each path. Full
reports, actual browser/tool identities and generated captures are retained.
The production frontend build and 22 validation packaging checks pass.

This is local selected-fixture and integration evidence. The exact location in
the user's screenshot has not been reproduced, arbitrary CDL graphs are not
certified, and hosted acceptance of this package update is pending. No new native
solver, independent physical, semantic, human-learning or performance acceptance
is inferred. Historical physical receipts, binary identities and review dates
remain unchanged. This branch stacks on the protocol-9 follow-up; it is separate
from the currently deployed protocol-8 preview.
