---
id: CHG-RETRIEVAL-READINESS
type: product-change
title: Expose source readiness and retrieval coverage without weakening scope
status: draft
base-revision: 18d6c6c5c6cca15678c305b91ddb420124fcaa8c
operations:
  add:
  - UC-INSPECT-RETRIEVAL-READINESS
  - FR-RETRIEVAL-READINESS
  modify: []
  remove: []
---

## Problem

Let trusted consumers distinguish current searchable evidence, pending/failed work, partial coverage and a successful search with no matching passage. The current release does not establish this complete outcome.

## Intended Product Outcome

Let trusted consumers distinguish current searchable evidence, pending/failed work, partial coverage and a successful search with no matching passage.

## Rationale

Deliver a complete, verifiable user journey while keeping ownership and current authority explicit.

## Affected Product Areas

See the proposed use case and requirement. Tracking: <https://github.com/juangcarmona/yaker/issues/9>.

## Open Questions

- Agree a minimal readiness/coverage contract with DomusMind and whether coverage is publisher-supplied metadata.

## Product Acceptance

- Report bounded operation/revision readiness and available coverage to the admitted publisher or scoped reader.
- Both text and semantic retrieval apply current exact-revision scope before ranking.
- No matching passage is not proof that the original lacks the fact; retirement and authorization failures remain enforced.
- Originals, OCR, family permissions and final human answers remain outside Yaker ownership.

## Out of Scope

Implicit product apply, runtime activation, expanded grants and unrelated module rewrites. This change records proposed behavior; tests of earlier slices do not qualify the new scope.
