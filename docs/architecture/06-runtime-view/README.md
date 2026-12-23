---
title: Runtime view
arc42-section: "06"
description: Runtime behavior and important interactions between building blocks.
---

# 6. Runtime view

## Runtime scenarios

### Publish and find a passage

1. Authenticate the publisher and check write access. In one transaction, check the precondition, store the exact input and reference, and record a job and receipt. A repeated identical request returns that receipt. A different payload with the same revision conflicts.
2. Lease the job for a bounded interval. Prefer headings and paragraph boundaries, then line boundaries and whitespace within long lines. Use the passage size and overlap configured for the source format, and record original byte spans and line numbers. Reject an unsplittable input that exceeds the endpoint limit with a specific failure. Embed outside the transaction. Store validated batches against the candidate revision and index generation only.
3. In one transaction, check the lease, source generation, expected predecessor, profile, dimensions and complete passage count. Publish the revision for both modes and mark the operation ready. A failed first publication stays hidden; a failed replacement leaves the previous revision visible.
4. Authorize the reader. Text search needs no embedding. For semantic search, capture the active profile and generation, embed the query and recheck the generation in the search snapshot. If it changed, discard the vector and retry once against the new profile or return an explicit error.
5. Rank only authorized, active passages and project their original text and locations. For the [handbook example](../../product/model/journeys/jrn-find-evidence.md), the reference resolves to `returns.md`, revision `r1`, line 2.

The [restricted search proposal](restricted-source-search.md) adds an explicit source-revision scope for service readers of a restricted collection.

### Withdraw while work is pending

Lock the source within the authenticated consumer and granted domain. If the expected revision is the active revision, or the pending first publication, clear the active pointer, advance the source generation and invalidate its pending work. If the source has no live revision, retire just the expected revision. A different live revision keeps the existing conditional protection. A request to repeat an already recorded withdrawal succeeds without modifying later revisions.

Record the exact retirement in PostgreSQL and synchronize the independent journal before acknowledging `204` with `Yaker-Withdrawal-Semantics: revision-retirement-v1`. Publication takes the same source lock and returns `409 revision_reused` for a retired pair, including a first publication sent late. On restore, replay records the retirement even when the backup predates the source, and preserves generation fences from earlier journal entries. With unknown publication admission, the consumer requires that exact response header even when the ordinary withdrawal request receives `204`. An earlier server can expose restricted search and still acknowledge a withdrawal without a durable record. Keep the revision excluded and retry with a server that returns the explicit confirmation.

A search started after acknowledgement cannot return the withdrawn revision. An already delivered copy cannot be recalled. The configured erasure period controls unreachable text and vectors. The exact retirement contains only identity and remains after physical content erasure.

### Permanently retire a source

`PUT /v1/domains/{domain}/retired-sources/{key}` uses the ordinary scoped write grant. It permanently fences the literal source key, including a key never before published. YAKER first commits the database fence, then syncs the independent journal and confirms the fence. Success returns `204` with `Yaker-Withdrawal-Semantics: source-retirement-v1`. Every later valid publication at that key receives nonretryable `409 source_retired`.

A pending fence hides content and blocks publication if journal sync or confirmation fails. Retry the same request. During restore, retain the current journal and set `YAKER_REQUIRE_WITHDRAWAL_JOURNAL=true` to require strict replay, even on an empty database or in a uniform domain. The predecessor rejects the new journal framing. Keep it out of service for any recovery requiring permanent records. [Proposed architecture decision](../09-architecture-decisions/ADR-0004-permanent-source-retirement.md)

### Change a profile without mixing vectors

Keep the old index active while building a separate generation from current source text. Record the new immutable profile and dimension count, plus the source snapshot watermark. Replay later publications and withdrawals, then briefly serialize changes for that scope and verify that every current revision and only those revisions have complete, compatible vectors. Check the labelled query set before switching.

Swap the active pointer atomically. Reject stale worker writes. On failure before the swap, discard staging and leave the pointer alone. If the old encoder is unavailable, suspend semantic search rather than use the new encoder with old vectors. After a swap, roll back only if the old generation and encoder still match the current source set, including withdrawals. Otherwise rebuild. Text search continues against the current source set.
