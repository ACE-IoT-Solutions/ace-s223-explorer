# Learning content source policy

Public URLs reviewed 2026-12-02; pinned-file accuracy review updated 2026-12-03. This policy applies to authored lessons, glossary terms, labs, and quiz references in the portal. Runtime capability statements are checked against the implemented contracts and verification records, not frozen roadmap descriptions.

## Evidence categories

- **Normative / primary:** W3C Recommendations, ASHRAE resource pages and ontology files. These support claims about published vocabulary and stated purpose. The licensed text of ASHRAE Standards 223 and 231 was not consulted; do not make clause-level claims or imply licensed-standard review.
- **Community implementation guidance:** Open223 documentation and Brick documentation. These are useful explanations and examples, but Open223 states that its tools and documentation are not official ASHRAE products and can lag the proposed standard. Pin ontology and shape versions before implementation decisions.
- **Application behavior:** Claims about the explorer must come from the repository implementation, schemas, and fixtures, not from ontology sources.
- **Education:** Lessons and lab instructions are original explanatory material. They may simplify concepts but must label editor abstractions and avoid presenting them as ontology terms.

## Reviewed source catalog

The URLs below were opened or returned by the web search tool on the review date. Availability and content can change; recheck before a release that relies on a version-sensitive claim.

| ID | Source | Use |
| --- | --- | --- |
| `portal-model-basis` | [Packaged reference-method page](../web/public/model-basis.html) | Application-specific validation policy and physical equations checked against current contracts and implementation; not attributed to the external background sources |
| `ashrae-223` | [ASHRAE Standard 223 resource portal](https://data.ashrae.org/standard223/) | Stated purpose, scope, resource distinction |
| `pinned-ontology` | [Standard 223 model — open223.info publication](https://github.com/open223/open223.info/blob/0c5d50bf1b7f463262cbeccf40eaa9f5df3298f8/223p.ttl) | Accepted publication at the pinned commit; exact source/hash in `ontology/PROVENANCE.md` |
| `open223-modeling` | [Open223 definitions](https://docs.open223.info/definitions/) | Graph terms and top-level concepts |
| `w3c-rdf` | [RDF 1.1 Concepts](https://www.w3.org/TR/rdf11-concepts/) | RDF graph terminology |
| `w3c-shacl` | [W3C SHACL](https://www.w3.org/TR/shacl/) | Validation concepts |
| `brick-schema` | [Brick concepts](https://docs.brickschema.org/brick/concepts) | Brick model concepts |
| `cdl` | [ASHRAE Standard 231 resources](https://data.ashrae.org/standard231/) | CDL purpose and scope |
| `qudt-units` | [QUDT project](https://qudt.org/) | Units, quantity kinds and dimensional analysis; coordinator reviewed the primary page |
| `doe-fdd-overview` | [DOE FEMP EMIS capabilities](https://www.energy.gov/cmei/femp/energy-management-information-system-capabilities) | Primary AFDD overview; coordinator reviewed its AFDD section. Detailed tutorial rule examples are educational reasoning, not a DOE-prescribed algorithm |
| `lbl-mixing-volumes` | [LBNL Buildings mixing volumes](https://simulationresearch.lbl.gov/modelica/releases/latest/help/Buildings_Fluid_MixingVolumes.html) | Primary model documentation; coordinator reviewed mass/energy storage, balance equations and assumptions. The linked latest release is an explanatory reference, not the portal's pinned simulator dependency |
| `brick-relationships` | [Brick relationships](https://docs.brickschema.org/brick/relationships.html) | Relationship meanings and usage |
| `s223-connections` | [Brick connections guide](https://docs.brickschema.org/modeling/connections) | Integration example for detailed topology |
| `open223-inference` | [Open223 inference guide](https://docs.open223.info/model-inference/) | Example SHACL and inference workflow |
| `open223-patterns` | [Open223 design patterns](https://docs.open223.info/design-patterns/) | Community modeling examples |
| `open223-resources` | [Open223 resources](https://docs.open223.info/open223-resources/) | Ontology explorer, examples, and limitations |
| `obc-cdl` | [LBNL OpenBuildingControl CDL specification](https://obc.lbl.gov/specification/cdl.html) | CDL context; not a substitute for licensed Standard 231 |

## Editorial and technical safeguards

1. Use original prose. Do not copy standards text or reproduce clause numbering from drafts.
2. Link each lesson to reviewed sources that directly support its subject. Keep source basis concise and state whether the material is normative, community guidance, application behavior, or educational interpretation.
3. Verify ontology terms against the selected ontology artifact. In particular, the ontology concept is `s223:Function`; `FunctionBlock` is this editor's application-level construct and must not be represented as a fictitious `s223:FunctionBlock`.
4. Treat RDF/Turtle or JSON export as serialization, not conformance evidence. Validation requires a selected ontology/shapes version and a real SHACL implementation.
5. Describe current implementation precisely. The portal runs the pinned production SHACL/AF profile offline, preserves complete/applicable/conforms and all-severity findings separately, and preserves arbitrary RDF read-only. Generator usability is a separate completed/applicable/no-violation policy. Generated Brick, P&ID, FDD and CDL/CXF/Modelica are implemented. A9 extends physical computation to supported branched/multiple-circuit graphs. Prior System-only runtime evidence is historical. Root owns the current physical-assembly oracle, rebuilt WASM/browser and hosted integration gates; source checks alone do not establish those outcomes.
6. Describe the network assumptions explicitly: signed air sources/sinks, throughflow anchors and split weights; relative linear constant-head water conductance, all-open pump calibration and explicit heads for multi-pump loops; per-node finite-volume air/water storage; graph-resolved measurement locations and separate controllers. Zone return and ideal water reservoirs are prescribed boundaries, not dynamic room/chiller states. Coil `conductanceRatio` means UA/Cmin and the shared heat transfer is signed. Unsupported components or inconsistent/underspecified inputs diagnose. Do not imply nonlinear hydraulic calibration, call the ratio effectiveness, or count boundary energy as stored fluid energy.
7. Base sample-specific labs on IDs in `examples/single-duct-vav.json` and the visible Load reference control. The fixture supplies parameters and bindings from which the portal validates, generates control artifacts and simulates the supported model. Those generated results are not live building telemetry or commissioning evidence.
8. When a source or implementation changes, recheck links and assertions, then update this review date. If a required source cannot be reached, disclose that limitation and avoid unsupported claims.

Final physical-assembly review: the default AHU is `s223:AirHandlingUnit`
Equipment, with `contains` links to eight direct components (sixteen in the branched
example) and child connection points mapped to its physical boundary ports. Pump,
VAV and served space remain outside. The retained system-only example uses the
separate logical `s223:System`/`hasMember` pattern and references actual member
ports; AirHandlingUnit is not a System subclass. These facts are checked against
the pinned ontology, fixtures and semantic-mapping contract, not inferred from a
visual frame. Brick AHU/hasPart derives from containment; System/REC includes is a
separate supported application projection, without formal ontology equivalence.

C7 correction witnesses and remaining C8–C10 acceptance gates are recorded in
[the follow-up ledger](../verification/c-followups.md). The accepted S223 vocabulary
source is the open223.info publication at the pinned commit; community explanatory
pages remain distinct from that accepted model artifact. CDL vocabulary uses the
pinned ace-cdl-explorer `cdl-*` crates and bundled CXF core, with no licensed-clause
claims.

The current generated P&ID boundary is independent RDF-derived layout, symbols
and routes: editor coordinates and authored waypoints are not generated-diagram
inputs. The lesson/quiz source witness is the application model-basis page and
current graphics entrypoint/layout invariance tests, not a requirement invented
for Standard223. Published CDL0.2.0 source identity is separate from complete
thermal/translation/browser acceptance; verify each claim at its evidence stage.
