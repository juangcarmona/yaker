---
id: CHG-MEMORY-PRODUCTION-READINESS
type: product-change
title: Integrate and qualify memory spaces for production continuity
status: draft
base-revision: 18d6c6c5c6cca15678c305b91ddb420124fcaa8c
operations:
  add:
  - UC-QUALIFY-MEMORY-CONTINUITY
  - FR-MEMORY-PRODUCTION-CONTINUITY
  modify: []
  remove: []
---

## Problem

Promote the existing synthetic private-memory and exact-handoff implementation only after integrating current restricted retrieval and qualifying recovery. The current release does not establish this complete outcome.

## Intended Product Outcome

Promote the existing synthetic private-memory and exact-handoff implementation only after integrating current restricted retrieval and qualifying recovery.

## Rationale

Deliver a complete, verifiable user journey while keeping ownership and current authority explicit.

## Affected Product Areas

See the proposed use case and requirement. Tracking: <https://github.com/juangcarmona/yaker/issues/8>.

## Open Questions

- Choose independent denial-history design, revocation freshness and the production retention/approval policy.

## Product Acceptance

- Preserve the local applied memory definition and implementation; integrate with current main instead of replacing its access/retirement changes.
- Withhold expired, withdrawn and revoked entries after an older database restore; agree retention and backup obligations.
- Prove complete exact handoffs, stable listing and recipient isolation across two Herd sessions.
- Separate stored accepted decisions/results from proposals, receipts and execution permissions.

## Out of Scope

Implicit product apply, runtime activation, expanded grants and unrelated module rewrites. This change records proposed behavior; tests of earlier slices do not qualify the new scope.

## Existing candidate

[PR #10](https://github.com/juangcarmona/yaker/pull/10) preserves source `9ad2bdb` and its applied-in-branch `CHG-MEMORY-SPACES` definition. It remains a synthetic integration candidate. Its runtime description documents restore and configuration-reload revocation limits. This readiness proposal does not claim that code is deployed or replace the accepted document retrieval boundaries.
