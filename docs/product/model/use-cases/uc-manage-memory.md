---
id: UC-MANAGE-MEMORY
type: use-case
title: Maintain private and shared memory spaces
status: draft
primary-actor: ACT-MEMORY-STEWARD
supporting-actors: [ACT-PUBLISHER, ACT-READER]
bounded-context: BC-RETRIEVAL
governed-by: [BR-ISOLATION, BR-CURRENT-SOURCE, BR-MEMORY-LIFECYCLE]
uses-terms: [TERM-SCOPE, TERM-MEMORY-SPACE, TERM-MEMORY-ENTRY]
---

## Goal

Give an agent, instance or session durable, explicitly bounded context, and allow deliberate sharing through named spaces.

## Trigger

An authorized application starts or resumes work that needs context beyond its current process or session.

## Preconditions

The caller has trusted identity and creation or access authority within the requested consumer/domain. A policy and accountable owner are specified.

## Main Flow

1. A steward with creation authority creates a space within an authorized consumer/domain, naming its purpose, owner, trusted associations and retention policy.
2. The steward grants explicit actions to participants. Content writers cannot grant themselves broader permissions.
3. An authorized publisher submits text/Markdown and metadata and tracks readiness. Updates use expected versions.
4. An authorized reader selects a space, lists entries with stable pagination, reads a whole entry or retained permitted revision, or searches with structured kind/status/provenance filters.
5. The steward closes, archives or withdraws the space when appropriate. Lifecycle controls apply to all its entries without implicitly promoting them elsewhere.

## Alternative Flows

A resumed instance can reopen existing authorized memory. A new instance or session starts with its own associations and only explicit grants. Archival retention can preserve closed work without making it part of ordinary recall.

## Failure Conditions

Guessed identifiers, forged associations, stale updates and denied actions change nothing and reveal no foreign content or counts. Closed spaces reject content writes. Direct reads and listing distinguish a pending or failed publication from available content. A multi-space request, if offered, must name every space and fail explicitly if any requested scope is denied; silent partial recall is forbidden.

Snapshot pagination fixes membership and order, not permanent access rights. Every page rechecks current grants and lifecycle eligibility. A revocation or withdrawal that prevents completing the snapshot reports incompleteness rather than silently dropping required entries or serving old accessible content.

## Postconditions

The same authorized context can be opened by a replacement model or resumed application without restoring a repository or conversation transcript. Every returned entry identifies its exact revision, current lifecycle status and provenance.
