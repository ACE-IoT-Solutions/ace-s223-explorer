# Learning links and change summaries

The core lessons and labs use `guideline36-two-zone`. Their shared measured
Property is `urn:pid:guideline36-two-zone:entity:supply-temp`. The selected source
identity is carried in `?select=<encoded IRI>`; `return=learn/lesson-1` or
`return=learn/lab/<id>/step-1` provides an internal return link. Lesson numbers
follow presentation order, preserving the existing stable lesson IDs. Optional
comparison labs identify their alternative examples explicitly.

Learning links reuse the current model when it has the requested example ID.
Replacing saved or edited work with a different example requires a browser
confirmation. Cancelling retains the current model and corrects the URL. This
protects local work without silently exporting it.

`workspace_manifests(dataset)` returns native `layers`, `lineage`, `diagnostics`
and output `fingerprints`, without SVG, control artifacts or simulation results.
It evaluates the existing consumer projections and does not run the physical
solver. It preserves the foreground workspace cache so a background summary
cannot make a later foreground response transport every generated artifact.
Fingerprints compare outputs within this runtime; they are not stable resource
identities or a cross-release interchange format.

The frontend waits for editor idle and the requested foreground artifact, then
debounces summary evaluation by 1500 ms. Completed per-consumer baselines survive
pending foreground updates. If an edit precedes the first summary, the original
dataset is evaluated as a baseline before the edited one. Project/source epochs
discard stale replies. An edit summary remains visible across tab switches until
dismissed or replaced by another committed edit. RDF is the model view and is
excluded from the five-use count.

This reduces transported data, not the cost of computing all projections. It
does not establish a new interactive-speed pass. The receipt in
`verification/pedagogy-review-2026-12-20/` records the captured functional scope;
human lab acceptance and independent physical validation remain separate.
