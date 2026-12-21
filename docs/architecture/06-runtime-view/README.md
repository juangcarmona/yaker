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

Lock the scoped source, verify the expected revision and advance its generation. Clear the active pointer and invalidate pending jobs and staged copies in the same transaction. Acknowledge only after commit. A worker finishing late fails its generation check. A request that starts after acknowledgment cannot return the old text; an already delivered copy cannot be recalled. Purge unreachable data once the configured erasure period has passed. Without one, keep it hidden and stored.

### Change a profile without mixing vectors

Keep the old index active while building a separate generation from current source text. Record the new immutable profile and dimension count, plus the source snapshot watermark. Replay later publications and withdrawals, then briefly serialize changes for that scope and verify that every current revision and only those revisions have complete, compatible vectors. Check the labelled query set before switching.

Swap the active pointer atomically. Reject stale worker writes. On failure before the swap, discard staging and leave the pointer alone. If the old encoder is unavailable, suspend semantic search rather than use the new encoder with old vectors. After a swap, roll back only if the old generation and encoder still match the current source set, including withdrawals. Otherwise rebuild. Text search continues against the current source set.
