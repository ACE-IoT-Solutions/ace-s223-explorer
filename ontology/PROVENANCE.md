# Pinned ASHRAE 223 ontology snapshot

`223p.ttl` is the ontology served by the `open223/open223.info` repository at commit
[`0c5d50bf1b7f463262cbeccf40eaa9f5df3298f8`](https://github.com/open223/open223.info/tree/0c5d50bf1b7f463262cbeccf40eaa9f5df3298f8/).
The file is a copy of the normative Turtle model referenced by the ASHRAE 223 website and
PPR2 draft. It declares ontology IRI `http://data.ashrae.org/standard223/1.0/model/all` and
metadata `git:master@6fdc11c60b930ccb042d775b66a9115547fd22a7 date:2026-10-06 20:01:58 UTC`.

- Official publication page: <https://data.ashrae.org/standard223/> (links to the ASHRAE Turtle file).
- Official Turtle IRI: <https://data.ashrae.org/standard223/223p.ttl>.
- Snapshot location: <https://raw.githubusercontent.com/open223/open223.info/0c5d50bf1b7f463262cbeccf40eaa9f5df3298f8/223p.ttl>.
- SHA-256: `08f80bd6e15052f28cdfd354bdf46ff96e5e1afdba36a4dbed5186fc1ea51c41`.
- Retrieved 2026-12-02.

The ASHRAE endpoint was protected by an anti-bot challenge during this retrieval. The pinned
copy is therefore provenance-traceable to a commit mirror, not independently byte-compared
against the live ASHRAE response. The official ASHRAE page identifies its Turtle link as the RDF
data model; it also identifies Open223 as third-party and not ASHRAE-developed or endorsed.
Do not silently refresh this file: review the upstream diff, update the commit/hash/date, and
re-run the verification spike. This snapshot includes `sh:TripleRule` and `sh:SPARQLRule`
declarations and imports QUDT 3.4.0 SHACL artifacts; it is not a self-contained ontology closure.
The ontology metadata declares `dcterms:license <http://www.apache.org/licenses/LICENSE-2.0>`,
`dcterms:rights "Copyright 2026 ASHRAE"`, and rights holder ASHRAE. These are source metadata;
the snapshot is retained with that provenance and no license is inferred for other standard text.
