---
id: UC-RETIRE-SOURCE
type: use-case
title: Permanently retire a source
status: draft
primary-actor: ACT-PUBLISHER
bounded-context: BC-RETRIEVAL
governed-by: [BR-ISOLATION, BR-CURRENT-SOURCE]
uses-terms: [TERM-SCOPE]
---

## Goal

Remove one source from retrieval and permanently prevent publication under its identity.

## Trigger

An authorized publisher declares that the source identity will never be published again.

## Preconditions

The publisher has write access to the source's exact scope and provides its literal key. The source may have no prior publication.

## Main Flow

1. The publisher requests permanent retirement of the exact source identity.
2. YAKER hides the source, stops pending publication work and durably records the permanent restriction.
3. YAKER returns a receipt that identifies the permanence of the retirement.

## Alternative Flows

Repeating the request confirms the same retirement. A new source uses a new identity. A publisher that expects to publish another revision uses ordinary withdrawal.

## Failure Conditions

A request outside the publisher's scope cannot retire a source. If retirement cannot be confirmed, the publisher can retry the same request without creating a new identity.

## Postconditions

Every revision under the retired identity remains ineligible for publication and retrieval, including after a database restore with the current independent retirement record. Physical content erasure follows retention policy.
