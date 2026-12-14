# Model reuse and input-language audit

The current app is http://127.0.0.1:4191/. Duplicate app servers on 4183, 4185, 4186, 4190 and 4192 were stopped. Vite now uses 4191 with strict port selection; project instructions retain this single-preview policy. Historical builds and evidence remain on disk. Port 4184 serves review documents.

The audit distinguishes model resources already available, supplied settings/defaults/implementation records, missing model prerequisites, and live simulation/telemetry samples. A context-record count is not a manual-entry count.

| Surface | Revision |
| --- | --- |
| Workspace header | “Adds nothing” → “Needs no new inputs”; clarify live-data availability separately. |
| Context counter | “You add N items” → “Supplied context: N records”; disclose model-backed settings, defaults and implementation sources. |
| Model-use counter | Count model resources, without implying user-entered facts. |
| Home and layer overview | Emphasize reuse of supplied settings and only providing missing inputs. |
| Tour | Generate the HMI from model bindings; review supplied physical inputs before running. |
| Teaching table | “Inputs and settings used”; captured counts include supplied defaults and implementation details. |
| Lessons, labs and glossary | Review existing values and their sources before supplying missing inputs or overrides. |
| Control forms | “Design settings” and “Design settings read from the model.” |
| Stage comparison | Compare shared model facts and supplied settings; distinguish changes in resources used from new RDF resources or manual inputs. |
| Quiz rationale | Clarify that design settings may already come from model Properties or examples; meaning, answer, IDs and revisions are unchanged. |
| Generators and current review documents | Regenerated the ten lessons, fifteen labs, curriculum review and question review outputs. Stable lesson and section identities remain unchanged. |
| API documentation | Explain that legacy `addedContext` records may reference model values, defaults or request overrides. No wire fields were renamed. |

Reviewed and retained accurate uses: explicit missing-input diagnostics, actions that actually create model elements, semantic relationships that add meaning, and RDF inference/resource-set additions. Frozen historical receipts were preserved.

Verification: 383 product/generator/current-document files scanned with no remaining targeted misleading phrases; 63 frontend tests; five lesson browser regressions; live HMI/Analytics/home checks on the canonical preview; three native incremental/full-generation regressions; generated-content drift checks; frontend type/build/visual/domain checks. No physics equations, receiver permissions or question answers changed.
