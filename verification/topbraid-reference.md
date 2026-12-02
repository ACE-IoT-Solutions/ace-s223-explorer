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

The old failing model's strict report comparison intentionally remains failing:
TopBraid omits unbound SPARQL `sh:value` and sometimes emits a generic outer
shape message; Shifty emits the focus value and the nested interpolated SPARQL
message. The independent Python report comparison on the published example
matches Shifty's actionable fields. These report representation differences
are recorded rather than silently discarded. The message priority rules are
specified in [SHACL section 5.3.2](https://www.w3.org/TR/shacl/#sparql-constraints-results).
This corpus evidence does not establish universal SHACL conformance.
