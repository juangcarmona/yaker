---
id: UC-SEARCH
type: use-case
title: Find a passage and verify its source
status: draft
primary-actor: ACT-READER
bounded-context: BC-RETRIEVAL
governed-by: [BR-ISOLATION, BR-CURRENT-SOURCE, BR-COMPATIBLE-VECTORS, BR-RESTRICTED-SOURCE-REVISIONS]
uses-terms: [TERM-SCOPE, TERM-EMBEDDING-PROFILE]
---

## Goal

Find a passage by words or meaning without giving the engine responsibility for answering the question.

## Trigger

A reader needs to check a term, identifier or procedure.

## Preconditions

The consumer has read access to one requested scope. For a restricted collection, the authenticated reader is authorized to assert the exact currently permitted source revisions.

## Main Flow

1. Send a nonblank query within the operator's length limit (2,000 Unicode code points by default), choose text or semantic search and request results up to the operator's maximum (1 to 20 by default, five when unspecified). Include explicit source revision scope when the collection is restricted.
2. Receive ranked passages with the source key, revision, reference and one-based inclusive line range for each excerpt.
3. Open the cited revision and check the excerpt against the original text.

## Alternative Flows

An empty collection or a text search without matches yields an empty list. Semantic neighbors may be weak matches; ranking is not a confidence claim.

## Failure Conditions

Reject invalid mode, query or count, and missing, invalid or oversized scope for a restricted collection. If semantic search cannot run safely, report the reason. Never substitute text results or an empty success. The caller may explicitly try text mode.

## Postconditions

The consumer has traceable evidence or a distinct empty or error response. No search changes the collection.
