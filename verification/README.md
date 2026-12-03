# Verification evidence

Evidence is tied to the inputs and engine build identified in each artifact.
Historical spikes remain available for reproducibility; they do not replace a
final release gate. A completed narrow test does not establish complete support
for Standard 223 or commissioned building operation.

| Area | Evidence and scope |
| --- | --- |
| Hosted release | [Published portal](https://ace-iot-solutions.github.io/ace-s223-explorer/), [release manifest](release-live.json), [Hosted browser checks](release-live-browser.log), [hosted receiver retry](receiver-hosted-origin.json). |
| Official source closure | [Complete Jena isomorphism](bulk-closure-jena.json): all 141,904 RDF 1.1 triples from the five pinned root/import documents match the current build-generated production source graph. [Artifact loading](official-source-artifact.md), [count audit](closure-rdf11-count-audit.json). |
| SHACL Core/SPARQL/AF | [Production profile and gates](a4-production.md), [feasibility verdict](a0-feasibility.md), [independent oracle reproduction](topbraid-reference.md). All root/imported shapes and severity levels participate; entry foci are the model's subjects and objects. |
| RDF term preservation | [Lexical audit](rdf-lexical-audit.md), [native tests](rdf-lossless-tests.log), [actual WASM regression](rdf-lexical-runtime.json): lexical forms, cardinality, blank-node scope, named graphs, and atomic failures. |
| Published models | [Immutable corpus](corpus), [actual packaged WASM measurements](published-models-wasm.json), and A1/A2/A11 inference/finding comparison JSON files. `scripts/check-reference-equivalence.py` requires exact inference graphs and actionable finding fields, including values and messages. |
| Historical logical System semantics | [Hierarchy and immutable corpora](system-hierarchy.md), [reference oracle](system-only-reference-topbraid/result.json), [branched oracle](system-only-branched-topbraid/result.json): System-only AHU models have 223/415 inferred triples and zero findings. Earlier aggregate-AHU corpora remain historical. |
| Physical default semantics | [AHU hierarchy](physical-ahu-hierarchy.md), [reference oracle](physical-reference-final-topbraid/result.json), [branched oracle](physical-branched-topbraid/result.json): physical AHU contains/mapsTo, 236/428 inferred triples and zero findings. |
| Toolchain | [Rust 1.85 backport](msrv185-backport.md), [upstream library tests](msrv185-upstream-lib-tests.log), exact source provenance and compatibility patches under `vendor/`. |
| Graphics, FDD, CDL | [Generator handoff](a-generator-handoff.md), [graphics review](graphics-final-review.json), [Modelica evidence](modelica-writer.md). Modelica syntax and bindings were checked independently; external Buildings-library execution is not claimed. |
| Portal authoring | [Physical containers and Brick continuity](b-physical-containers.md), [development browser log](physical-web-development.log), [receiver-configured production log](physical-web-production.log): group/member editing, drag/undo, boundary continuity, persistence, exchange, derived outputs, keyboard/mobile interaction, and accessibility. |
| Learning | [Content QA](c-learning-content.md), [five reproduced labs](c-labs-reproduction.md), generated quiz reviews, and content consistency tests. |
| Quiz receiver | [Current-sheet-only receiver](receiver-web-context.md), [actual browser delivery and duplicate retry](receiver-live-delivery.json), and mocked validation/storage checks. The endpoint is configured as a repository secret; hosted-origin proof is recorded with the release. |

A9 numerical and browser acceptance is complete; see the
[general-network handoff](a9-network-handoff.md), [strict parameter checks](parameter-targets.md),
and [local release manifest](release-local.json). Hosted acceptance remains tracked
in the [release record](release.md), which identifies the committed checkout,
packaged WASM, native/browser results, and actual Pages deployment. Local build artifacts, browser traces, downloaded oracle jars,
and expanded inference working files are intentionally ignored by Git.
