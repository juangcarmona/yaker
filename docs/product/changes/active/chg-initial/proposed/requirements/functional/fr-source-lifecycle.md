---
id: FR-SOURCE-LIFECYCLE
type: functional-requirement
title: Keep publication and withdrawal consistent
status: draft
derived-from: [UC-PUBLISH, UC-WITHDRAW, BR-CURRENT-SOURCE, BR-ISOLATION]
verification:
  - id: SIZE
    scenario: Accept valid text of exactly 1 MiB. Reject one byte more, invalid UTF-8 and a PDF before processing.
  - id: REPLACE
    scenario: Replay the first submission twice and observe one operation. Fail a replacement and observe only the first revision in both search modes.
  - id: WITHDRAW
    scenario: Withdraw during replacement, finish the old work and repeat withdrawal. Neither mode returns any passage from that source.
  - id: DENY
    scenario: With read access alone, attempts to publish, inspect status or withdraw cannot change state or disclose source details.
---

## Requirement

YAKER must let authorized publishers track, replace and withdraw a source without duplicates, partial publication or resurrection of withdrawn material.

## Rationale

Publishers need to know exactly which policy a reader could find after a retry or correction.
