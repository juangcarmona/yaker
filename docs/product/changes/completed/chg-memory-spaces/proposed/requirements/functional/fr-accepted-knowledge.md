---
id: FR-ACCEPTED-KNOWLEDGE
type: functional-requirement
title: Keep accepted decisions and results distinct from proposals and history
status: draft
derived-from: [UC-MANAGE-ACCEPTED-KNOWLEDGE, BR-MEMORY-LIFECYCLE, BR-ISOLATION]
uses-terms: [TERM-MEMORY-ENTRY]
verification:
  - id: APPROVE
    scenario: Publish proposed decision and result entries. Ordinary recall excludes both until a separately authorized approver accepts their exact revisions; a writer's approval attempt is denied and attributed fields cannot be forged.
  - id: EDIT
    scenario: Edit the body of an accepted decision. The old approval does not authorize the changed body; the accepted revision stays current until an authorized valid transition replaces or invalidates it.
  - id: SUPERSEDE
    scenario: Accept a replacement against the expected predecessor and switch current validity atomically. Failed publication or a competing replacement cannot create two current accepted successors, lose the predecessor or form a supersession cycle.
  - id: HISTORY
    scenario: Supersede one decision, invalidate another and archive an accepted result. Ordinary recall excludes all three, while explicitly authorized historical reads report the exact content and actual status until withdrawal or expiry.
  - id: RECEIPT
    scenario: Acknowledge a handoff containing a proposed result and leave that result proposed. Only an explicit authorized approval may accept it.
---

## Requirement

YAKER must provide explicit, version-bound acceptance, rejection, atomic supersession and invalidation for decisions and results, with provenance and reasons. Ordinary recall and explicit historical retrieval must distinguish validity from archive visibility and retention.

## Rationale

A stored or frequently retrieved statement is not necessarily approved, and an approved historical decision is not necessarily current.
