# Schematic auto-layout research

2026-12-12. Research baseline and implementation record. The generic Rust implementation is present; rebuilt WASM and visual acceptance are being integrated with the current review follow-ups. The measurements below retain the pre-change baseline.

The pump problem begins in node placement. Routing already penalizes crossings and bends, but cannot eliminate the long pipe spans created by the current arrangement. A successful path search is a weaker criterion than a compact, readable P&ID.

## Reproduced baseline

The `branched-air-water` example carries the physical equipment and parallel branches shown in the screenshot; `sequence-supply-reset` shares that physical topology. Captured with the current native CLI:

```sh
target/release/s223-cli generate-project examples/branched-air-water.json
```

See [captured artifacts](../../verification/layout-research/branched-current-artifacts.json), [generated SVG](../../verification/layout-research/branched-current.svg), and [measurements and input hashes](../../verification/layout-research/baseline.json).

| Measurement | Current result |
| --- | ---: |
| Scene dimensions | 2736 × 1076 SVG units |
| Scene routing diagnostics | 0 |
| CHW pump position | (70, 976) |
| AHU frame | (58, 92), width 1836, height 784 |
| Water circuit | 7 nodes, 8 edges; strongly connected |
| Sum of eight water-route lengths | 5396.02 units |
| Sum of Manhattan distances between their current endpoints | 4964 units |

The endpoint lower bound is about 92% of existing route length. Moving equipment, headers and boundary anchors is necessary to make the circuit substantially shorter. These measurements cover `Scene.lines` water routes only; they exclude boundary-continuation paths, observation leaders and reading labels. They make no whole-diagram crossing-count or improved-layout claim.

## Causes in the current implementation

1. [`layout.rs:157`](../../crates/s223-graphics/src/layout.rs#L157) selects air edges for ranking whenever an air network exists. Water-only equipment is omitted from that main layout graph.
2. [`layout.rs:233`](../../crates/s223-graphics/src/layout.rs#L233) places the omitted equipment afterward. It selects the first direct main-network neighbour; equipment connected through other water-only components cannot use those components to find the coil bank. Unanchored equipment defaults to the left padding. Auxiliary rows start below the main layout.
3. The external pump's neighbour is the AHU container at the outer scope. Its placement is consequently associated with the entire AHU's origin and height, rather than the location of its water interfaces. The pump should remain physically outside the AHU while being placed near those interfaces.
4. [`routes.rs:135`](../../crates/s223-graphics/src/routes.rs#L135) commits routes sequentially against earlier tracks. It does not revisit earlier choices using a whole-diagram score. Boundary continuations are routed later against the main-line track collection, without adding each newly routed continuation to that collection.
5. [`routing.rs:145`](../../crates/pid-model/src/editor/routing.rs#L145) already charges for length, bends, nearby parallel overlap and crossings. Increasing a crossing penalty alone does not address the omitted water topology or the remote pump placement.

## Working examples in our projects

| Project and actual implementation | Useful strategy | Limits when applying it here |
| --- | --- | --- |
| `ace-cdl-explorer/web/src/lib/types.ts:34`, generic `layoutFor` branch around line 93 | Dependency-depth columns; node heights derived from port counts; align a node with the average vertical centres of its predecessors | The building-controller branch also has name-specific placement rules. Preserve the generic strategy; do not import those names as S223 semantics. State-breaking control blocks are different from a physical recirculation loop. |
| `ace-cdl-explorer/web/src/lib/graphRouting.ts:26` | Route candidates scored by length, bends, obstacle intersections, parallel congestion and crossings; true same-source branches distinguished from unrelated signals | Our native router already incorporates these ideas and rejects obstacle intersections. Replacing it with this older soft-collision candidate router would not solve placement. |
| `ace-planning-diagramming-tool/src/lib/diagram/auto-layout.ts:25` | Repeated neighbour-average ordering, followed by local adjacent swaps that retain improvements to the crossing score | Transfer the algorithm into the native layout engine; the network-layer categories and card dimensions are specific to that product. |
| `ace-planning-diagramming-tool/src/lib/diagram/structured-layout.ts:75` | Weighted connectivity ordering, bounded local search for shorter edge spans, and exact subset search for up to 15 networks | A useful model for bounded optimisation of small schematic groups. The exact search optimises that project's ordering objective, not arbitrary P&ID geometry. |
| `ace-planning-diagramming-tool/src/lib/diagram/edge-geometry.ts:249` | Score a set of routes together and revisit choices, instead of optimising every edge permanently in isolation | Its candidate paths include curves and direct segments. Keep our orthogonal physical-pipe requirements and hard obstacle constraints. |

The planning tool has executable determinism, overlap and routing tests alongside these files. This investigation inspected their implementation and tests; it did not rerun their project suites or establish improved P&ID results from them.

## External references

| Reference | Strategy to use | Assessment |
| --- | --- | --- |
| [ELK Layered](https://eclipse.dev/elk/reference/algorithms/org-eclipse-elk-layered.html) and its [phase overview](https://eclipse.dev/elk/blog/posts/2025/25-08-21-layered.html) | Explicit cycle breaking, rank assignment, crossing minimisation, coordinate placement and routing. Supports ports and cross-hierarchy edges. Node placement includes compaction choices. | Best overall reference for a staged, compound, port-aware layout pipeline. Treat it as a benchmark candidate; this research did not run ELK against our graphs. |
| [Adaptagrams / libavoid](https://www.adaptagrams.org/) and [router API](https://www.adaptagrams.org/documentation/router_8h.html) | Visibility-based routing, then crossing detection/rerouting and orthogonal segment separation. Controls include crossing, shared-path and port-direction costs. | Strong routing reference once placement is improved. It is a connector router, so it does not determine where our pump belongs. |
| [Orthogonal Connector Routing paper](https://users.monash.edu/~mwybrow/papers/wybrow-gd-2009.pdf) | Separate visibility-graph search from the final ordering, centring and separation of shared segments. | Explains why obtaining a valid shortest route is only one stage of diagram generation. |
| [Graphviz dot](https://graphviz.org/docs/layouts/dot/) and [orthogonal-routing limitations](https://graphviz.org/docs/attrs/splines/) | Directed ranks, cluster constraints and edge-length/crossing reduction | Useful comparator for ranking. Its documented orthogonal mode does not handle ports or dot edge labels, making it a poor direct replacement for this port-sensitive schematic. |

ELK also documents a [straightening versus diagram-size tradeoff](https://eclipse.dev/elk/reference/options/org-eclipse-elk-layered-nodePlacement-bk-edgeStraightening.html). We should measure both compactness and route quality rather than assume straighter edges always produce a smaller drawing. Its [feedback-edge option](https://eclipse.dev/elk/reference/options/org-eclipse-elk-layered-feedbackEdges.html) routes feedback around nodes; enabling it alone is not a compact-loop policy.

## Recommended implementation sequence

1. Build connected layout graphs for each medium from actual RDF-derived connections and `mapsTo` boundaries. Identify strongly connected components so closed water circuits receive an explicit layout policy. Keep every semantic connection and direction intact.
2. Lay out the air path and coil bank, then optimise the complete connected water circuit around the coils. Give splitters, valves and mergers their own supply/return lanes. Place the external pump close to those lanes, outside the physical AHU frame. Use all connected interfaces, including their internal anchor positions, rather than the first container neighbour.
3. Order parallel branches using neighbour averages and bounded swaps. Jointly choose boundary-port ordering and permitted symbol orientations to reduce crossings and pipe span. Compute containers from their actual children, label bounds and reserved routing corridors; then compact unused space.
4. Route with hard obstacle and port-direction constraints. Include physical lines and boundary continuations in the same track accounting. Revisit congested routes using bounded whole-diagram improvement passes; separate unrelated coincident segments afterward. Genuine junctions and shared connection-point identities must remain distinguishable from crossings.
5. Compare candidate placements after routing. Reject candidates with collisions, invalid containment or missing connections. Score the remaining candidates on crossings, ambiguous overlaps, total pipe length, bends and actual drawing area; use stable tie-breaking. Measure parameter sensitivity before fixing weights or precedence between these visual objectives.

Keep layout and routing in Rust, deriving the schematic independently from RDF. Browser code should continue to render the resulting geometry. The first change should replace the water-network auxiliary-placement policy; retain the existing router while measuring that improvement before deciding on a replacement library.

## Acceptance and comparison fixtures

Use the screenshot's branched topology, a single-coil closed loop, multiple AHUs sharing a water circuit, nested assemblies, a water-only plant, and the generated two-zone example. Include long labels and shuffled input/identifier order.

Capture native SVG and screenshots before and after. Record total visible geometry bounds, pipe length, bends, unconnected crossings, unrelated collinear overlaps, label/pipe collisions, boundary crossings, missing routes and runtime. Count actual junctions separately. Include boundary continuations and observation leaders in the appropriate metrics rather than silently omitting them.

For the reproduced case, require the pump and headers to form a compact circuit near the coil bank, with lower water-route length and drawing height, while preserving all eight water connections and physical containment. Set numeric regression budgets from an actually rendered and reviewed candidate. Preserve deterministic output and the existing editor-coordinate independence invariant.

## Generic implementation

The native pipeline now builds per-medium topology from actual connection endpoints, branches and recursive boundary mappings. Iterative strongly connected components and deterministic ranking handle cycles; barycenter sweeps order parallel paths. Medium selection uses nested component coverage, with no AirHandlingUnit, pump or coil identifier rule. Secondary circuits use weighted distances to all connected internal interfaces and can occupy clear space beside or below a primary network. Disconnected networks remain visible as separate blocks.

Physical containment and logical System membership retain their RDF meanings. Port placement follows actual medium/direction profiles and peer geometry. Container headers and glyph captions reserve real space. The router accounts for physical lines and boundary continuations together, then uses bounded whole-drawing improvement and compares fully routed placement candidates. Observation leaders contribute to quality and complete bounds. Search is deliberately bounded for large graphs; this is a heuristic rather than a global-optimum claim.

The current native graphics suite passes 51 tests, including 1,469 compatible ordered profile pairs from 94 distinct declared port profiles, an opaque-IRI case, input-order independence, closed loops, nested assemblies, shared water circuits across two AHUs and the shipped model matrix. The catalogue sweep tests partial graph projection and layout; it does not certify every combination as a complete SHACL-conformant or physically solvable installation. `verification/sixth-pass/graphics-tests.log` records the integrated run. Final visual and native/WASM measurements must use the same frozen source and fixture before replacing the baseline comparison.

The final native branched-fixture capture preserves the baseline separately. [Measured results](../../verification/layout-research/final-metrics.json) show the same eight physical water connections at 3,437.37 total path length versus 5,396.02 before (36.3% shorter), drawing height 814 versus 1,076 (24.3% lower), and total area 25.6% smaller. The pump stays outside the physical AHU, near the circuit, and every physical route is present and orthogonal with zero scene diagnostics. These percentages compare those eight physical water paths; boundary continuations and observation leaders are excluded from that particular length comparison and are identified separately in the receipt. [Rendered schematic](../../verification/layout-research/branched-final.png) and [native SVG](../../verification/layout-research/branched-final.svg) provide the visual witness. This does not claim a globally crossing-free or optimal layout.
