---
id: UC-HANDOFF
type: use-case
title: Transfer a complete work context to named recipients
status: draft
primary-actor: ACT-PUBLISHER
supporting-actors: [ACT-MEMORY-STEWARD, ACT-READER]
bounded-context: BC-RETRIEVAL
governed-by: [BR-ISOLATION, BR-HANDOFF-COMPLETENESS, BR-MEMORY-LIFECYCLE]
uses-terms: [TERM-HANDOFF, TERM-MEMORY-SPACE, TERM-MEMORY-ENTRY]
---

## Goal

Transfer an exact complete work context without exposing unrelated private memory.

## Trigger

A sender wants another authorized participant or session to continue bounded work.

## Preconditions

Sender and intended recipients have verified identities in one consumer. The sender can publish the handoff and management can delegate its required access.

## Main Flow

1. The sender prepares a handoff space with intended recipients and all required sections and exact revision references or explicitly published copies.
2. Authorized management grants the required bounded read access. The sender requests sealing of the expected revision.
3. YAKER verifies readiness, sharing rights and completeness and fixes the sealed manifest.
4. A recipient directly retrieves the sealed handoff and every required item. Pagination exposes whether retrieval is complete.
5. The intended recipient explicitly acknowledges that revision. YAKER records receipt without approving its claims or executing its pending work.

## Alternative Flows

A draft can be corrected; a sealed revision cannot be mutated. A correction is a new revision with new receipts. Denied, withdrawn, expired, pending or invalidated required content prevents sealing or new acknowledgement. A recipient's access can be revoked independently of other participants. Previous receipts remain audit facts, not permission to read withdrawn content.

## Failure Conditions

Missing required sections, stale expected versions, incomplete readiness or denied sharing fail without sealing a partial handoff. Lost access or ineligible evidence prevents a new receipt without exposing denied details.

## Postconditions

A sealed revision has a fixed manifest and explicit per-recipient receipts. Later changes cannot reinterpret an earlier receipt as acknowledgement of different content.
