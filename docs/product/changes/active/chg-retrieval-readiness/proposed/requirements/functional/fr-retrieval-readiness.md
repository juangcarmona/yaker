---
id: FR-RETRIEVAL-READINESS
type: functional-requirement
title: Expose source readiness and retrieval coverage without weakening scope
status: draft
derived-from:
- UC-INSPECT-RETRIEVAL-READINESS
verification:
- id: CASE-1
  scenario: Report bounded operation/revision readiness and available coverage to the admitted publisher or scoped
    reader.
- id: CASE-2
  scenario: Both text and semantic retrieval apply current exact-revision scope before ranking.
- id: CASE-3
  scenario: No matching passage is not proof that the original lacks the fact; retirement and authorization failures
    remain enforced.
- id: CASE-4
  scenario: Originals, OCR, family permissions and final human answers remain outside Yaker ownership.
---

## Requirement

Yaker MUST expose bounded current revision and operation readiness only within the caller's admitted scope, distinguishing failed or pending indexing from successful retrieval without matching evidence. Any declared partial coverage MUST preserve publisher attribution and MUST NOT assert completeness of an original Yaker does not own. Text and semantic searches MUST enforce exact current source-revision scope before ranking.

## Rationale

Let trusted consumers distinguish current searchable evidence, pending/failed work, partial coverage and a successful search with no matching passage.
