# Shared ACE CDL/CXF visualization

CDL and CXF inspection views use the published ACE CDL Explorer packages directly:

| Package | Pinned version | Used for |
| --- | --- | --- |
| `@ace-iot/cdl-inspector` | 0.1.0 | Canonical CXF parsing, exact instance/connector IDs and effective parameters |
| `@ace-iot/cdl-diagram` | 0.1.2 | Source-graph layout, routing, symbols and signal presentation |
| `@ace-iot/cdl-diagram-vue` | 0.1.2 | Shared viewer, nodes, wires, composite navigation, selection, pan and zoom |

The npm lockfile records registry integrity hashes. Builds require no sibling
checkout, source alias, copied package implementation or runtime CDN. The npm
packages include their own license and third-party notices.

The Control layer offers the same viewer for exported CXF and original Guideline
36 source composites. Both load on demand. A separate module worker owns an
independent packaged inspection WASM instance and invokes the shared diagram
builder. It caches only the last exact CXF source; scope navigation reuses that
inspection. Only visible instance metadata crosses back to the browser. Telemetry
records, when provided, go directly to the shared viewer and do not rebuild geometry.
Inspection and display publication wait for editor idle; the viewer worker does
not share the S223 editor's native command queue.

Rust exports original source CXF and actual generated-instance assignments. It
also provides exact S223 Property aliases and Function links keyed by the shared
inspector's JSON-encoded path IDs. No suffix matching or display-label matching
is used. Definitions never invent attached Function links. Model Property labels
remain plain text provenance, outside the CXF topology. The former local native
source-canvas SVG, card layout and routing implementation has been removed.

The S223 Function authoring editor still owns model commands, persistence,
containment, Property binding rules and authored geometry. Its CDL symbols come
from the shared `BlockSymbol` component. It is not a second CXF viewer. Physical
S223 equipment and generated P&IDs retain the Rust layout/routing appropriate to
physical connections. The upstream packages expose read-only visualization;
they do not supply S223 authoring commands or physical equipment layout.

Worker protocol revision 8 replaces the source-canvas SVG/extent fields with
`cxfJson`, `scopePath`, `bindings` and `functionIds`. Rebuild the native WASM and
regenerate the G36 and engine protocol contracts together. Cached incompatible
engines are rejected before use.

Upstream API and release documentation:
https://github.com/ACE-IoT-Solutions/ace-cdl-explorer/blob/main/docs/reusable-packages.md

The 0.1.2 diagram packages carry the upstream crossing-gap fix. Registration
of gaps follows the owning vertical signal, and the viewer masks only that
carrier instead of painting a disk over every intersecting wire. Local acceptance
and selected dark/light pixel fixtures are recorded separately in
`verification/shared-cdl-0.1.2-2026-12-22/`; these do not certify arbitrary graphs
or change physical validation scope.
