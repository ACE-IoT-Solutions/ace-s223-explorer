# B12/B16 follow-up reuse audit

Read-only inspection of the current workspace and sibling checkouts on 2026-12-03. This records implementation evidence for `docs/plans/02-web-app.md`; it does not complete B12 or B16.

## B12 — CDL canvas reuse

### What exists in `ace-cdl-explorer`

- The user-facing palette, canvas and inspector are combined in [`GraphEditor.vue`](../../ace-cdl-explorer/web/src/components/GraphEditor.vue). It imports `BlockSymbol.vue`, `BrickPoint.vue`, and helpers from `../lib/types`, `blockHelp`, `graphRouting`, and `signalUnits`.
- [`blockCatalog.ts`](../../ace-cdl-explorer/web/src/lib/blockCatalog.ts) exports the palette, while [`types.ts`](../../ace-cdl-explorer/web/src/lib/types.ts) exports `Connector`, `Block`, `Project`, `edgeEndpoints`, `layoutFor`, and re-exports `palette`. `Connector` has `name`, scalar type (`Real | Boolean | Integer | String`), optional unit/display metadata, and optional `brick_class`. `Block` holds `block_type`, `category`, inputs/outputs, parameters, child blocks/connections, and equations.
- Canvas routing is isolated in [`graphRouting.ts`](../../ace-cdl-explorer/web/src/lib/graphRouting.ts) (`routeWirePoints`, `roundedWire`, `wireBridges`); symbol rendering/data are [`BlockSymbol.vue`](../../ace-cdl-explorer/web/src/components/BlockSymbol.vue), [`blockSymbols.ts`](../../ace-cdl-explorer/web/src/lib/blockSymbols.ts), and generated [`blockSymbolData.ts`](../../ace-cdl-explorer/web/src/lib/blockSymbolData.ts). These are the most plausible candidates for selective adaptation, subject to separating project-specific assumptions.
- The UI's actual interaction is click-to-connect: click an output, then click an input (`pending`, `chooseInput`). `chooseInput` only rejects same-node wiring; there is no UI-side connector-type compatibility check in that function. Graph validity is consequently delegated to the CDL model/verification path. The canvas uses pointer drag for moving block heads and background pan; wires are not dragged from one connector to another. Parameter editing is an inspector operation (`setParameter`), not part of the wire gesture.
- Registry authority is Rust `cdl-blocks`, not a published JS package. [`crates/cdl-blocks/src/lib.rs`](../../ace-cdl-explorer/crates/cdl-blocks/src/lib.rs) exports `Registry`, `Definition`, `BlockImpl`; [`catalog.rs`](../../ace-cdl-explorer/crates/cdl-blocks/src/catalog.rs) exposes `legacy_catalog_classes(core)` and builds host-visible block classes/parameter defaults from `cdl-model` interfaces. The web package has no cdl-blocks dependency; its `build` invokes `scripts/generate-web.sh`, indicating generated web assets are the integration seam. [`crates/cdl-blocks/README.md`](../../ace-cdl-explorer/crates/cdl-blocks/README.md) explains that editor-facing ports/parameters are based on authoritative core declarations.

### Reuse decision and boundaries

Use the sibling implementation as a behavioral/reference source and adapt small presentational pieces, not as a direct Vue component dependency. `GraphEditor.vue` is tightly coupled to the sibling `Project`/`Block` schema, nested composite graphs, project layout keys, Brick boundary cards, example fetches, equations, quiz/modelica symbols, and the sibling's signal color semantics. Importing it wholesale would make S223 authoring depend on that schema and introduce unrelated editor behavior. `graphRouting.ts` and interaction behavior are candidates for a Rust-backed adaptation; the user explicitly requires distinct S223 equipment and control-block visual identities. Do not copy the CDL symbol artwork or visual styling. `BlockSymbol.vue` is an interface/behavior reference only. Record upstream provenance and preserve the sibling MIT notice for substantial routing/interaction reuse. The sibling top-level `LICENSE` is MIT, as is `crates/cdl-blocks/LICENSE`; review the latter and all source headers when redistributing copied portions. No npm package boundary currently exists for these components or `cdl-blocks`.

For the palette, make the existing planned A15/WASM boundary the source of truth: export a narrow serializable registry DTO (block id/title/category, typed inputs/outputs, editable parameter declarations/defaults, supported implementation status) from the engine/WASM, then render it in the Vue app. Do not make the browser reach into another checkout or treat `blockCatalog.ts`'s legacy/sibling palette as the authoritative S223-compatible registry. The B12 requirements exceed sibling behavior: freeform connector drag/drop, explicit compatibility feedback, S223 property-to-block binding on equipment, and P&ID signal lines need S223-specific hit testing, endpoint model, and validation. Existing `GraphEditor.vue` provides useful canvas/layout/route patterns, but does not satisfy those behaviors directly. Keep a clear distinction between syntactic connector type compatibility and engine diagnostics; reject incompatible drops before committing an edit, while allowing the engine to return authoritative diagnostics.

## B16 — learning portal parity

### Useful sibling patterns

- `ace-hmi-primer`: [`src/lib/learning-terms.ts`](../../ace-hmi-primer/src/lib/learning-terms.ts) annotates lesson prose with first-use expansions and glossary term IDs; [`src/components/LearningText.vue`](../../ace-hmi-primer/src/components/LearningText.vue) renders those segments. Lessons render titled sections, examples and graphics through [`src/App.vue`](../../ace-hmi-primer/src/App.vue), with components such as `AirSystemSchematic.vue`, `CommandDemo.vue`, and `LifecycleTabletop.vue`. Quiz structure/rendering lives in [`src/components/QuizPage.vue`](../../ace-hmi-primer/src/components/QuizPage.vue); it shows difficulty and topic, maps topic IDs to lesson titles, and offers a review-lesson action. Question data is `src/data/questions.json`.
- `bacnet-network-calculator`: [`src/components/GlossaryLink.vue`](../../bacnet-network-calculator/src/components/GlossaryLink.vue) is a small inline glossary affordance injected with `openGlossary`; [`src/components/PrimerPage.vue`](../../bacnet-network-calculator/src/components/PrimerPage.vue) uses glossary links inline throughout prose and scenarios. Quiz questions carry `topic` and `difficulty` in [`src/lib/bacnet-quiz.ts`](../../bacnet-network-calculator/src/lib/bacnet-quiz.ts), and [`src/components/QuizPage.vue`](../../bacnet-network-calculator/src/components/QuizPage.vue) surfaces both.
- Public machine-facing metadata is exemplified by `bacnet-network-calculator/public/schemas/*.schema.json`, `agent-guide.html`, `robots.txt`, `sitemap.xml`, `favicon.svg`/PNG, and `site.webmanifest`, linked from its `index.html`, `capabilities.json`, and `llms.txt`.

### Current `ace-s223-explorer` parity gaps

- Inline glossary: lesson prose stores `termIds` per section in [`web/src/data/lessons.ts`](../web/src/data/lessons.ts), but [`web/src/components/LearnPage.vue`](../web/src/components/LearnPage.vue) renders sections through `ContentText` as plain content. [`web/src/components/ContentText.vue`](../web/src/components/ContentText.vue) provides link handling, but no inline glossary term link contract is present. Glossary exists separately in `web/src/data/glossary.ts` and `web/src/components/GlossaryPage.vue`.
- Lesson titles: `LearnPage.vue` already displays `item.title` in the lesson selector and `lesson.title` in the article heading, so that portion of the plan is already present. One remaining raw-ID label is each lab's related lesson list (`{{ id }}` in `LearnPage.vue`); resolve IDs to `lessons[].title` there.
- Snippets/figures/demos: lessons include prose, sources, and labs are separately represented in `web/src/data/labs.ts`; there is no lesson section component/schema for source-linked code/Turtle snippets, figures, or embedded interactive demo slots. Existing interactive experiences are in `web/src/components/ModelWorkflow.vue` and `web/src/components/GeneratedPage.vue`; these are app-level flows, not reusable lesson embeds. Source citations are already represented by lesson `sources` and `web/src/data/sources.ts`, so section embeds can point to that curated catalog.
- Quiz topic/difficulty: `web/src/data/questions.json` currently uses `lessonIds` and `sourceIds`; a grep of its question entries shows no `topic` or `difficulty`. `web/src/components/QuizPage.vue` selects/reviews by related lessons but does not display per-question difficulty. Add explicit schema/data and user-visible labels, mapping topic IDs to `lessons[].title`, following sibling behavior.
- Public discovery/access: current `web/public` contains only `model-basis.html`, `capabilities.json`, and `llms.txt`. Missing from the requested parity list are a public project JSON schema, agent guide, `robots.txt`, sitemap, favicon, and web manifest. `capabilities.json` and `llms.txt` are existing starting points. Existing project typing is [`web/src/types/project.ts`](../web/src/types/project.ts); publish schema for the actual import/export format rather than drafting from unrelated editor records.
- Supported subset page: `model-basis.html` documents application model and solver assumptions, but there is no separately discoverable `supported-subset` page in `web/public`. This must state the actual supported constructs and limits; do not imply standard conformance.

## Scope note

These are bounded reuse references, not requests to copy sibling app code wholesale. Sibling trees are separate checkouts; they are not installed dependencies of this project. Reuse decisions should preserve this project's own editor model, engine/WASM contract, curated sources, and current-only Google Sheets receiver boundary.

## User routing steering and required witnesses

The user explicitly wants this editor's own node/block visual identity and the
sibling's routing and interaction quality. Root's source audit found orthogonal
candidate lanes, 12 px clearance, 24 px outside-box lanes, 20/32 px terminal stubs,
16 px track spacing, target-lane bias, crossing penalty 90, bend penalty 22,
rounded corners radius 10, joined same-source fanout and bridged distinct signals.
Its soft-collision fallback must not be copied: retain endpoint boxes as obstacles
and use a hard-clear fallback or explicit impossible-route diagnostic.

Required browser/geometric witnesses before routing is accepted:

1. East-to-west ports with an intervening blocker.
2. A target behind its source, routing around both endpoint bodies.
3. Close vertical offsets and multiple target ports with ordered lanes.
4. Joined same-source fanout and bridges for distinct-signal crossings.
5. Internal AHU routes inside its shell, external routes crossing mapped boundary
   aliases only, including nested VAV/physical assemblies.
6. Authored waypoints retained, orthogonal legs, waypoint/node/group dragging at
   45%, 100%, 180% zoom with exact attachment and one undo.
7. No stale detour after drag release.
8. Shared Rust routing behavior preserves semantic endpoint identity, attachment,
   orthogonal legs, clearance and distinct-signal crossings in both views. The
   generated schematic derives its layout independently from RDF and does not
   copy editor coordinates, as required by the owner's later instruction.
