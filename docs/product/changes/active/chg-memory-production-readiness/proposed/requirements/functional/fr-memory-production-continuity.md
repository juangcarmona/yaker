---
id: FR-MEMORY-PRODUCTION-CONTINUITY
type: functional-requirement
title: Integrate and qualify memory spaces for production continuity
status: draft
derived-from:
- UC-QUALIFY-MEMORY-CONTINUITY
verification:
- id: CASE-1
  scenario: Preserve the local applied memory definition and implementation; integrate with current main instead
    of replacing its access/retirement changes.
- id: CASE-2
  scenario: Withhold expired, withdrawn and revoked entries after an older database restore; agree retention and
    backup obligations.
- id: CASE-3
  scenario: Prove complete exact handoffs, stable listing and recipient isolation across two Herd sessions.
- id: CASE-4
  scenario: Separate stored accepted decisions/results from proposals, receipts and execution permissions.
---

## Requirement

Yaker MUST preserve memory expiry, withdrawal, revocation and exact revision access across restart and older database restoration before the synthetic memory slice serves real content. It MUST retain consumer/principal isolation and complete finite handoffs without weakening current restricted retrieval or permanent source retirement. Production retention, backup obligations and approval authority MUST be explicit rather than inferred from the pilot ceiling.

## Rationale

Promote the existing synthetic private-memory and exact-handoff implementation only after integrating current restricted retrieval and qualifying recovery.
