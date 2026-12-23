---
id: FR-SOURCE-LIFECYCLE
type: functional-requirement
title: Keep publication and withdrawal consistent
status: draft
derived-from: [UC-PUBLISH, UC-WITHDRAW, UC-RETIRE-SOURCE, BR-CURRENT-SOURCE, BR-ISOLATION]
verification:
  - id: SIZE
    scenario: With default limits, accept valid text of exactly 1 MiB and reject one byte more. Configure a different Markdown limit and the boundary moves for Markdown only. Reject invalid UTF-8 and a PDF before processing. A zero or negative limit stops YAKER from starting.
  - id: REPLACE
    scenario: Replay the first submission twice and observe one operation. Fail a replacement and observe only the first revision in both search modes.
  - id: WITHDRAW
    scenario: Withdraw during replacement, finish the old work and repeat withdrawal. Neither mode returns any passage from that source.
  - id: RESTORE
    scenario: Withdraw a source, restore a backup taken before the withdrawal and search. Neither mode returns the source.
  - id: PERMANENT
    scenario: Retire an unknown source and replay the request. Reject delayed and new revisions after both requests and after restoring an older database with the current retirement record. Keep the same key usable in another scope.
  - id: RETAIN
    scenario: With an erasure period set, the withdrawn text and its vectors are gone once it elapses. Without one, they stay stored and never appear in a search.
  - id: DENY
    scenario: With read access alone, attempts to publish, inspect status or withdraw cannot change state or disclose source details.
---

## Requirement

YAKER must let authorized publishers track, replace and withdraw a source without duplicates, partial publication or resurrection of withdrawn material. A publisher can permanently retire a source identity within its scope, including before first publication. Later requests cannot publish any revision under that identity. The operator sets a size limit for each accepted format in each deployment.

## Rationale

Publishers need to know exactly which policy a reader could find after a retry or correction.
