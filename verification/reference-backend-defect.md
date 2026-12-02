# pySHACL Oxigraph backend: unusable for this rule corpus

The optional pySHACL 0.40.2 / pyoxigraph 0.5.13 backend passed the tiny smoke
cases but failed a targeted official-rule check: a CONSTRUCT using prebound
`this` only inside FILTER/BIND expressions returned an empty graph. RDFLib
returned the expected label. The official `ConceptShape` label rule uses that
pattern. On portal snapshot `c67fec9762d0`, this dropped 41 expected label triples.

The evidence was a direct query against pySHACL's `DataGraph` abstraction with
each backend, using the same prebinding and official REPLACE expressions. This
is a storage-adapter limitation, not evidence that either SHACL implementation
may skip those rules. `scripts/reference_rules.py` now uses the RDFLib backend
and repeats the entire schedule until a global fixed point.

Historical folders `published-vav-global-rules` and `portal-c67-global-rules`
identify pyoxigraph in their metadata. They are exploratory runs, not the
authoritative corpus gate. The published VAV's 44 inferred triples happened to
match because that input already supplies its labels. New authoritative runs
use the `-rdflib` suffix and retain original asserted-input bytes. Those runs
subsequently exposed a second defect and are also not authoritative for labels.

The long-running full-closure Oxigraph-backend validation job (session 5798,
owned PID 68741) was terminated after the concrete defect was proven; it was
not restarted after a polling timeout and is not a passing verification result.
The separate completed RDFLib validations remain historical evidence, with
their recorded recursive-shape warnings and global-schedule limits.

## RDFLib REPLACE defect

RDFLib 7.6.0 `Builtin_REPLACE` passes its regex flags as the fourth positional
argument to Python `re.sub`, which is the replacement count. The official
case-insensitive hyphen replacement therefore replaces only two hyphens. On the
old portal snapshot this produces 17 incorrect label literals, even though the
inferred triple count agrees (232). The candidate and independent Jena engine
replace every matching hyphen and produce isomorphic inferred graphs.

The two lengthy data-focus jobs (owned PIDs 80175 and 81343) were terminated
after this concrete reference defect was established. Neither is a passing
verification result. TopBraid/Jena is now the independent rule reference; see
[topbraid-reference.md](topbraid-reference.md). No production code is changed to
imitate either reference defect.
