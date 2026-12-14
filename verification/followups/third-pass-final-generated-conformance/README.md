# Third-pass current generated-artifact conformance

`result.json` is the terminal audit for all 14 current-schema shipped projects and their 12 control artifacts. Every project input and generated artifact was freshly captured using the immutable CLI identified in `provenance.json`. `matrix.json` records the exact input/output hashes.

S223 validation runs TopBraid 1.4.4 global SHACL-AF inference followed by constraints, compares the complete native inferred graph modulo blank-node names with exact RDF terms, and compares actionable findings. Jena 5.2.0 independently evaluates constraints over the TopBraid closure; this is not a second independent AF engine. Both engines validate Brick, including a mandatory invalid Equipment-to-Point negative control. All 12 control exports pass the published CXF reader and actual OpenModelica/Buildings translation.

Thirteen external validator input sets are byte-identical to the completed checkpoint in `../third-pass-generated-conformance`; their external receipts are reused only after exact input-byte/hash matching. Native inferred-graph/finding comparisons were rerun against every fresh capture. The changed legacy physical-handler case was externally revalidated in full. `provenance.json.externalReceiptReuse` attributes every reused case and input. No old project input or generated artifact replaces a fresh capture.

The earlier directory is a preserved checkpoint, whose six changed project-layout hashes must not be described as the final current source set. This final directory's result checks the current files against all captured input hashes. Later editor-only route changes are outside this artifact generator's claimed source scope; the root integration run records the final runtime/WASM separately.
