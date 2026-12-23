---
id: UC-INSPECT-RETRIEVAL-READINESS
type: use-case
title: Expose source readiness and retrieval coverage without weakening scope
status: draft
primary-actor: ACT-READER
---

## Goal

Let trusted consumers distinguish current searchable evidence, pending/failed work, partial coverage and a successful search with no matching passage.

## Trigger

The authorized actor explicitly requests the capability or starts the reviewed workflow.

## Preconditions

The relevant identity, audience, purpose, current revision and operation permissions are valid. Missing product decisions remain unresolved.

## Main Flow

1. Report bounded operation/revision readiness and available coverage to the admitted publisher or scoped reader.
2. Both text and semantic retrieval apply current exact-revision scope before ranking.
3. No matching passage is not proof that the original lacks the fact; retirement and authorization failures remain enforced.
4. Originals, OCR, family permissions and final human answers remain outside Yaker ownership.

## Alternative Flows

Clarify an ambiguous target or missing fact. Distinguish unsupported, unavailable, incomplete and denied outcomes.

## Failure Conditions

Recheck current authority before disclosure or effects. Fail without inventing success when a dependency, revision or authorization changes.

## Postconditions

Return the verified outcome and relevant references. Retain bounded recovery metadata without secrets or raw family content in telemetry.
