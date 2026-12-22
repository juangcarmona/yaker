---
id: FR-HANDOFF
type: functional-requirement
title: Seal and acknowledge complete handoffs
status: draft
derived-from: [UC-HANDOFF, BR-HANDOFF-COMPLETENESS, BR-ISOLATION, BR-MEMORY-LIFECYCLE]
uses-terms: [TERM-HANDOFF]
verification:
  - id: COMPLETE
    scenario: Create a handoff whose required manifest exceeds one page. A different authorized session directly retrieves every required revision and records receipt of exactly the sealed version; semantic ranking cannot truncate the transfer.
  - id: INCOMPLETE
    scenario: Make a required entry pending, failed, withdrawn, expired, invalidated or denied and reject sealing or new receipt without disclosing denied source details. Optional missing evidence is explicitly labelled optional.
  - id: REVISE
    scenario: Seal a handoff, acknowledge it, then correct its contents. The earlier receipt remains tied to the old revision and cannot acknowledge the corrected one; repeated receipt requests create no duplicates.
  - id: REVOKE
    scenario: Revoke one recipient after sealing. That recipient cannot retrieve or acknowledge the handoff or its manifest through known references; another still-authorized recipient retains access to eligible content.
  - id: BOUNDED
    scenario: Share a handoff with another agent and keep the sender's private memory unreadable. Receipt neither accepts the included proposed result nor executes a pending tool action.
---

## Requirement

YAKER must provide exact revision manifests, complete direct retrieval and recipient-bound receipts for handoffs, rechecking access and required content availability on each operation. Corrections, omissions and revocations must be explicit.

## Rationale

A bounded manifest and exact receipt let sender and recipient verify continuity without treating a model summary as proof of completeness.
