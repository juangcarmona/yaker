---
id: ADR-0003
title: Filter authorized revisions before ranking restricted searches
status: Proposed
date: "2026-12-21"
deciders: [juangcarmona]
---

<!-- markdownlint-disable-next-line MD025 -->
# ADR-0003: Filter authorized revisions before ranking restricted searches

## Context

The current API derives consumer and domain from authenticated grants and returns the active revision. DomusMind's development client proves the service cycle with synthetic content. Some document collections contain readers with disjoint rights. Product Change CHG-RESTRICTED-SOURCE-SEARCH proposes a generic contract for that case.

## Decision

Propose an explicit operator-configured restricted collection mode. Authenticate the service client, audience and domain as usual. Only a reader independently allowed to assert document authorization may pass a bounded set of exact source keys and revisions. Intersect this set with the authenticated consumer and domain and the current searchable revision in both text and semantic paths before candidate selection, ranking, counts or excerpt reads. Missing scope fails closed, an explicit empty scope returns empty without model calls, and an oversized request reports a bounded error. Never reinterpret any of these as full-domain search.

Keep authorization of humans and originals in the application. Treat the allowlist as a decision by the trusted application reader. The publisher cannot change reader policy. Use service audience and scope, network reachability, explicit contract validation and no human/direct agent tokens for restricted family collections. Make query diagnostics metadata-only and avoid response caches across actors. Consumers recheck current rights before disclosure because they can change after the retrieval request.

Use a distinct search route for the restricted contract. The previous search handler ignores unknown JSON fields. A distinct route makes an older server reject the request and lets the operator deny the old route for restricted collections. Use a new collection for the pilot and verify its policy before writing any restricted data. Rollback closes serving access to that collection until its contract and grants can be enforced again.

## Alternatives considered

- Post-filter top-k in the client. An excluded match can crowd out valid evidence and contribute to observable search behavior.
- One collection per reader or ACL set. It can work for a small uniform audience and multiplies index storage and invalidation as memberships diverge.
- Replicate the complete household ACL into Yaker. This duplicates policy and introduces stale decisions under revocation.
- Store only metadata for private documents until the restricted path and its application authorization are qualified.

## Consequences

- Benchmark candidate selection in development with representative allowlist sizes and test hard exclusion, ranking, stale revisions and outage behavior.
- Uniform collections keep their current contracts. Release restricted collections disabled until compatible consumers and production identity are qualified.
- Rebuilds and backup restore must preserve withdrawal and never revive content for a revoked application user.

## References

- [Restricted search Product Change](../../product/changes/active/chg-restricted-source-search/change.md)
- [Candidate HTTP contract and qualification](../06-runtime-view/restricted-source-search.md)
- [Yaker retrieval boundary](ADR-0001-retrieval-boundary.md)

<!-- pdac:cite id="BR-ISOLATION" digest="sha256:24636074dbea2f96804d2f54fd430fec7b10c9a56613e87c432b444b12516e0b" -->
<!-- pdac:cite id="UC-SEARCH" digest="sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793" -->
