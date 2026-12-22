---
id: UC-MANAGE-ACCEPTED-KNOWLEDGE
type: use-case
title: Accept, replace and retire decisions and results
status: draft
primary-actor: ACT-MEMORY-STEWARD
supporting-actors: [ACT-PUBLISHER, ACT-READER]
bounded-context: BC-RETRIEVAL
governed-by: [BR-ISOLATION, BR-CURRENT-SOURCE, BR-MEMORY-LIFECYCLE]
uses-terms: [TERM-MEMORY-SPACE, TERM-MEMORY-ENTRY]
---

## Goal

Expose current accepted conclusions while preserving deliberately retained history and explicit withdrawal choices.

## Trigger

A publisher proposes a decision/result, or circumstances require accepting, replacing or retiring existing knowledge.

## Preconditions

The entry is in an authorized space, evidence and rationale are supplied, and the approving caller has a grant distinct from ordinary writing.

## Main Flow

1. A publisher submits a decision or result proposal with its rationale and supporting references in an authorized space.
2. An authorized approver accepts or rejects the exact ready revision and records a reason. Publication alone cannot accept it.
3. Ordinary recall returns only eligible accepted knowledge, with its approver, revision, status and evidence references.
4. When circumstances change, an approver atomically accepts a replacement and supersedes its predecessor, or invalidates it with a reason.
5. Authorized management chooses historical retention through archiving, withdrawal from all content access, or physical erasure under policy.

## Alternative Flows

A failed replacement keeps the predecessor current. Concurrent acceptance or supersession uses expected versions and cannot silently overwrite another decision. An edited accepted body becomes a new proposal; it cannot preserve the old approval. Historical reads require explicit permission and state selection. Handoff receipt and search ranking never confer acceptance.

## Failure Conditions

Denied approval, unready candidates, stale content/lifecycle versions and cyclic replacements fail without changing which accepted revision is current. Withdrawal or expiry takes precedence over pending approval.

## Postconditions

Every accepted conclusion identifies its exact approved text, authenticated approver and validity state. Ordinary recall cannot return retained superseded or invalidated knowledge as current.
