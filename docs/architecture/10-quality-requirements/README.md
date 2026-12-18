---
title: Quality requirements
arc42-section: "10"
description: Quality goals and concrete scenarios for evaluating them.
---

# 10. Quality requirements

## Quality tree

Isolation and revision correctness are release conditions even if ranking improves. Search usefulness comes next. Measure latency, cost and recovery on a named corpus and deployment before setting service objectives.

## Quality scenarios

The following are proposed checks, not measurements.

| Stimulus and environment | Expected response and evidence | Product link |
| --- | --- | --- |
| Two consumers each use two domains with identical keys. Reuse pooled connections and alternate grants. | Zero unauthorized passages, counts, status details or mutations. Compare ordering with foreign data present and absent. | [BR-ISOLATION](../../product/changes/active/chg-initial/proposed/business-rules/br-isolation.md) |
| Retry a publication, interrupt its worker and withdraw before the lease expires. | One logical operation. After withdrawal, zero hits in either mode, including after restart. | [FR-SOURCE-LIFECYCLE](../../product/changes/active/chg-initial/proposed/requirements/functional/fr-source-lifecycle.md) |
| Submit a different profile at the same length, then change only the length. Repeat during query and reindex. | Zero invalid comparisons or visible writes. No switch on a failed rebuild. A text lookup still succeeds. | [BR-COMPATIBLE-VECTORS](../../product/changes/active/chg-initial/proposed/business-rules/br-compatible-vectors.md) |
| Run both modes on the same frozen identifier and paraphrase sets. | Report hit counts at five, exact source matches and the difference between modes against the proposed thresholds. | [QR-RETRIEVAL](../../product/changes/active/chg-initial/proposed/requirements/quality/qr-retrieval.md) |
| Replace a direct endpoint with a compatible route, then force a timeout and rate limit. | Same client request shape. No silent fallback. At most three attempts per job batch within its deadline. | [CON-INDEPENDENCE](../../product/changes/active/chg-initial/proposed/requirements/constraints/con-independence.md) |

For capacity review, report p50 and p95 search time by mode during idle and concurrent indexing, plus throughput, failure rate, publication lag and peak storage during a rebuild. Include query count, concurrency, input sizes, hardware and profile so comparisons are reproducible.
