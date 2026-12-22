---
id: QR-MEMORY-CONTINUITY
type: quality-requirement
title: Detect incomplete and stale memory before claiming continuity
status: draft
quality-attribute: reliability
applies-to: [JRN-CONTINUE-WORK, UC-MANAGE-MEMORY, UC-HANDOFF, UC-MANAGE-ACCEPTED-KNOWLEDGE]
verification:
  - id: CANARY
    scenario: Publish synthetic known notes, decisions and handoffs. Independently detect missing entries, wrong revisions, stale decisions, incomplete manifests and absent receipt records even while health endpoints remain green.
  - id: PORTABLE
    scenario: Two sessions using different model/provider configurations receive the same complete authorized handoff revision and explicit decision statuses without a data migration. Evaluate interpretation separately rather than assuming byte identity guarantees understanding.
  - id: PRIVACY
    scenario: Inspect operational events for one correlated lifecycle journey and find space/operation identifiers, timestamps and outcome counts, with no memory text, prompts, secrets or sensitive references.
---

## Requirement

Continuity must be demonstrated by reading back synthetic expected records and complete handoffs, not by process health alone. Every pilot result must identify the tested revisions, permissions, model configuration and lifecycle state, distinguish unavailable from empty results, and report missing or stale context.

## Measurement

Before the pilot, the owner reviews expected evidence for a bounded set of English and Spanish continuity questions, complete manifests and lifecycle transitions. Measure direct read/list latency, handoff completion and resumption effort, plus search relevance separately. Unauthorized, withdrawn or expired disclosures and silently incomplete handoffs are acceptance failures. Numeric latency, load, relevance and resumption-effort targets require owner agreement before qualification; existing handbook search thresholds are not automatically reused. No measurement has been performed by this proposal.
