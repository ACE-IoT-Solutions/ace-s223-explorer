# Historical source-loading prototype

This isolated harness explored encoded RDF source loading before production
integration. Its phase timings do not establish release conformance or the full
reference cold-start budget. The optimized Node 22 phase probe measured 188 ms
for artifact decode plus bulk graph construction versus 936 ms for incremental
Turtle parsing.

The final production design verifies all five pinned source hashes, canonicalizes
blank nodes per document with RDFC-1.0, preserves separate document scopes, and
checks the complete 141,904-triple graph against Jena. Its current artifact,
source, and runtime evidence are recorded in
[official-source-artifact.md](../../official-source-artifact.md) and
[cold-performance.md](../../cold-performance.md).

The earlier first-seen-order representation and its 6,164,560-byte artifact were
prototype measurements. Production uses the separately verified deterministic
6,183,835-byte artifact described in the current evidence.
