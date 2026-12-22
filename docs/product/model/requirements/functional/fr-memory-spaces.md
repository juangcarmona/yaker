---
id: FR-MEMORY-SPACES
type: functional-requirement
title: Store and retrieve bounded memory by explicit space
status: draft
derived-from: [UC-MANAGE-MEMORY, BR-ISOLATION, BR-CURRENT-SOURCE, CON-INDEPENDENCE]
uses-terms: [TERM-MEMORY-SPACE, TERM-MEMORY-ENTRY]
verification:
  - id: PRIVATE
    scenario: Give two agents and two instances colliding entry identifiers in separate spaces. Guessed keys, forged session associations, search, listing and direct reads expose no content or counts across grants.
  - id: RESUME
    scenario: Publish a ready entry in agent memory, restart with a new instance and model, and directly read the same authorized content revision and provenance without a repository or transcript import.
  - id: READ
    scenario: List more entries than one page permits and retrieve every eligible entry exactly once from a stable snapshot. Direct reads return the complete stored text and revision, independently of embedding availability; pending or failed publications are explicit.
  - id: CONFLICT
    scenario: Retry publication, then race two edits against one expected version. One visible revision remains and the stale mutation cannot overwrite its content or lifecycle metadata.
  - id: LEGACY
    scenario: Run existing document clients before and after creating explicit memory spaces. Their publication/search/withdrawal behavior is unchanged and their old domain grants expose no new space.
  - id: CLOSE
    scenario: Close an instance space and reject further content writes while permitted reads remain. Archiving removes it from ordinary recall; authorized unarchive restores only still-eligible entries and grants nobody new access.
---

## Requirement

YAKER must support explicitly owned private and shared memory spaces, verified associations, structured metadata, publication tracking, complete direct entry/revision reads, snapshot pagination and authorized filtered recall. New spaces preserve the legacy document namespace and consumer boundary. Direct reads of ready retained content must not require a live embedding provider.

## Rationale

Durable private context requires deterministic complete retrieval as well as ranked evidence, with isolation that survives runtime and model changes.
