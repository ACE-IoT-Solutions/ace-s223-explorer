# Shared ACE visual primitives

Exact source snapshot from `../ace-visual-system`, including semantic theme tokens,
Vue primitives and their original icon assets. `manifest.json` records each source
path and content hash. The snapshot keeps GitHub Pages builds self-contained.
Import components from this directory; import `system.css` once from the host.
Keep host styles to layout and product-specific rendering, preserving component
variants, typography, focus, disabled/error/loading and numeric-stepper behavior.

`npm run build` checks every recorded source hash. To compare this snapshot with
the sibling working tree, run `node scripts/check-ace-vendor.mjs --upstream` from
the repository root. Review upstream changes before refreshing source and hashes;
do not change these shared primitives to accommodate portal-specific styling.
