# Separate correctness observation for the review team

The performance work exposed an existing fallback behavior that this patch does not fix: SPARQL constraints with a blank-node focus can return an extra finding. This is outside the performance acceptance claim.

The isolated reproduction copies the pre-performance `vendor/shifty-engine/src/report.rs` from Git HEAD into a temporary engine crate; it does not overwrite working sources. Run `python3 verification/performance-review/compare-engine-baseline.py`. [Baseline results](isolated-baseline-probe.json) and [candidate observation](blank-focus-observation.log) reproduce the same issue.

The shape targets `ex:Thing` and checks:

```sparql
PREFIX ex: <urn:perf:>
SELECT $this ?value WHERE {
  $this ex:reading [ ex:value ?value ] .
  FILTER(?value < 0)
}
```

Three focus nodes have readings -1, 2 and -3. With named focus nodes, there are two findings. Replacing the third focus with a blank node produces three findings: one for the first named focus and two for the blank focus. The unchanged fallback path substitutes the focus term into the query algebra; a blank-node pattern has existential rather than constant semantics there.

The baseline produces four distinct query records for the named-node fixture. The new regression produces the same two findings with one canonical query record. The declaration cache stores no per-focus result and does not change fallback focus substitution. The blank-focus problem is therefore independently reproduced before the performance patch; it remains a separate correctness follow-up.
