---
id: UC-WITHDRAW
type: use-case
title: Withdraw a source
status: draft
primary-actor: ACT-PUBLISHER
bounded-context: BC-RETRIEVAL
governed-by: [BR-ISOLATION, BR-CURRENT-SOURCE]
uses-terms: [TERM-SCOPE]
---

## Goal

Stop returning an obsolete or revoked source.

## Trigger

The owner withdraws the document.

## Preconditions

The publisher has write permission for the source's scope.

## Main Flow

1. Identify the source and its expected current revision, or the pending first revision if none is ready.
2. YAKER hides the source and invalidates outstanding publication attempts before acknowledging withdrawal.

## Alternative Flows

Repeating the same withdrawal while the source is absent succeeds without revealing its history. A later publication requires a fresh revision.

## Failure Conditions

A stale request must not delete a newer revision. If withdrawal cannot be confirmed, report failure so the publisher can check and retry.

## Postconditions

Subsequent searches cannot return the source, even after a backup is restored. Physical erasure and backup expiry are separate from search visibility. The operator of each deployment may set how long withdrawn content is kept before erasure and when backups expire. Without a set period, nothing expires and the content stays hidden.
