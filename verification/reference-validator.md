# Independent semantic oracle

`scripts/reference_validator.py` uses pySHACL, independently of the Rust engine.
It rejects missing imports and changed import hashes instead of silently validating
against a partial ontology. Imported artifacts are pinned in
`ontology/imports/manifest.json`, including their source URLs and retrieval date.
Original source notices remain in the artifacts.

Create an isolated environment and install `verification/reference-requirements.txt`.
Run from the repository root:

```sh
uv venv --python 3.12 .venv
uv pip install --python .venv/bin/python -r verification/reference-requirements.txt
.venv/bin/python scripts/reference_validator.py input.ttl --output verification/reference-run
```

The oracle runs SHACL advanced rules iteratively with the data and pinned ontology
closure in one graph, without separate RDFS/OWL pre-inference. Rust comparisons
must use these same semantics and input hashes. Output includes a validation report,
canonicalized RDF for graph comparison, versions, hashes, elapsed time and counts.
Validation errors are expected oracle results; interpreter/engine exceptions fail
the command and must not be counted as semantic conformance.
Warnings are captured in the result. A recursion warning or any other warning
makes `referenceComplete` false, requiring investigation before using the result
as a conformance oracle. In particular, a validator backing out of recursive
shapes must not be treated as proof those shapes passed.

`--inventory-only` verifies import closure without executing validation. Passing it
does not prove any shape, rule, official example, or Rust/WASM engine works.

SHACL support and rule settings follow the [pySHACL documentation](https://github.com/RDFLib/pySHACL).
The oracle harness itself does not establish production conformance. Published
examples, negative cases, native/WASM output equivalence and performance still
require direct verification.

`scripts/reference_oxigraph.py` is now a **historical experimental path**, not an
authoritative gate: its backend loses an official CONSTRUCT/BIND prebinding case.
See `reference-backend-defect.md` and the reproducible
`scripts/reference_backend_probe.py`. Passing its two tiny smoke cases did not
establish the broader behavior.

The authoritative inference command is `scripts/reference_rules.py`, using
RDFLib and repeating the entire schedule until a global fixed point. A single
`validate(iterate_rules=True)` call may iterate individual rules without revisiting
all dependent shape targets: the VAV example needed three whole-schedule passes.
Asserted input bytes are retained with each new rule run.

For model validation use `scripts/reference_data_focus.py` after global inference.
It loads **all** root/imported shapes and uses pySHACL's supported combined
shape/focus selection to restrict entry foci to the named model nodes, while
leaving nested constraint evaluation unrestricted. It explicitly rejects
blank-node model scope rather than claiming coverage it has not verified. The
published example selected 76 shapes, including eight QUDT shapes, with no warning.
Ontology-metadata validation is a separate broader UnionAll profile; its recursive
QUDT warning does not prove a passing full-closure metadata audit.

`scripts/compare_shacl_findings.py` compares resolved paths, focus/value terms,
components, severities and messages with multiplicity. It fails on absent complex
path metadata; anonymous source-shape identity/witness sharing is not compared.
