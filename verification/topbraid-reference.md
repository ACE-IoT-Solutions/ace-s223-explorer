# Independent offline TopBraid reference

TopBraid SHACL 1.4.4 with its bundled Jena dependencies runs locally under Java
17. The downloaded distribution URL and SHA-256 are pinned in
`topbraid-toolchain.json`; downloaded jars and compiled classes stay in ignored
`target/reference-tools`. This is a verification tool, not a portal dependency.

`spikes/topbraid/ReferenceRunner.java` loads ordinary Jena models from the pinned
ontology and four local imports, so OWL import URLs do not trigger network loads.
It repeats the whole SHACL-AF schedule until no new triples appear (20-pass
failure bound). Validation selects entry foci from asserted and inferred model
subjects and objects, including literals. All root/imported shapes remain
available and nested constraint evaluation is unrestricted. Source inspection
of TopBraid's `ValidationEngine` confirms its focus filter applies only when
selecting entry targets, not nested checks.

Compile and run from the repository root after extracting the pinned ZIP:

The portable `python3 scripts/reference_topbraid.py DATA --output OUTPUT`
launcher downloads and verifies the tool archive and verifies every ontology
checksum before compiling and running. `--java-bin` selects a JDK bin directory.
The equivalent manual commands are:

```sh
/opt/homebrew/opt/openjdk@17/bin/javac \
  -cp 'target/reference-tools/topbraid-1.4.4/shacl-1.4.4/lib/*' \
  -d target/reference-tools/classes verification/spikes/topbraid/ReferenceRunner.java
/opt/homebrew/opt/openjdk@17/bin/java -Xmx3g \
  -cp 'target/reference-tools/classes:target/reference-tools/topbraid-1.4.4/shacl-1.4.4/lib/*' \
  ReferenceRunner verification/corpus/portal-reference-mapped-water-actuation-42ade8164d9d.ttl \
  verification/portal-42ad-topbraid validate
```

The corrected portal snapshot yields 238 inferred triples and zero validation
findings. Its complete inferred graph is isomorphic to the candidate's actual
WASM output; the report findings also match. The older c67 snapshot yields 232
inferred triples, also exactly isomorphic, and 11 findings from each engine.
The published Open223 example yields 44 inferred triples, exactly isomorphic,
and 11 findings from each engine. Counts are supplementary evidence; the graph
comparison checks actual RDF terms modulo blank-node identity.

Historical c67 candidate reports retain their original strict comparison failure.
That candidate fabricated a focus `sh:value` for property-shape SPARQL results
with no bound value. Production now omits that value, preserving the node-shape
fallback and explicit `?value` bindings; see `shacl-report-value-regression.log`
and `vendor/production-report-values.patch`. The A2/A11 native comparisons retain
all actionable fields and match TopBraid's 10 and 16 findings respectively.
Historical candidate artifacts are not rewritten to appear current.

TopBraid sometimes emits a generic outer-shape message where the candidate emits
the nested interpolated SPARQL message. The independent Python report comparison
on the published A1 example matches the candidate's actionable fields. The
message priority rules are specified in
[SHACL section 5.3.2](https://www.w3.org/TR/shacl/#sparql-constraints-results).
This corpus evidence does not establish universal SHACL conformance.

The complete source closure is independently compared with Jena's direct parse
of all five pinned documents in
`production-closure-jena-native-comparison.json`: all 141,904 RDF 1.1 triples are
isomorphic. The older RDFLib inventory of 141,913 counted nine plain/string-typed
label pairs separately; `closure-rdf11-count-audit.json` records the correction.
Export the current compiled source with `cargo run --release -p s223-shacl --bin
export-shapes` and compare using `spikes/topbraid/ReferenceGraphComparison.java`.
