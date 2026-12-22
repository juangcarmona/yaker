---
id: FR-MEMORY-RETENTION
type: functional-requirement
title: Apply memory expiry, revocation and erasure across retrieval paths
status: draft
derived-from: [UC-MANAGE-MEMORY, UC-HANDOFF, UC-MANAGE-ACCEPTED-KNOWLEDGE, BR-MEMORY-LIFECYCLE, BR-ISOLATION]
uses-terms: [TERM-MEMORY-SPACE, TERM-MEMORY-ENTRY]
verification:
  - id: EXPIRE
    scenario: Cross an entry or space expiry deadline while physical cleanup is delayed. Search, listing, direct history reads and new handoff receipts expose none of the expired content; an entry cannot extend its space's deadline.
  - id: ERASE
    scenario: Withdraw an entry, wait for the configured erasure deadline and verify removal of body, sensitive references and derived indexes. Backup expiry and minimal audit metadata retention are reported separately without storing the body in audit logs.
  - id: RESTORE
    scenario: Withdraw or expire content and revoke a reader, then restore a backup from before all three actions. No read is admitted until withdrawal, expiry and current authorization state are reconciled; neither content nor revoked access reappears.
  - id: DERIVE
    scenario: Publish a registered shared snapshot and summary chain, then withdraw their source and block subsequent derived reads even while cleanup is pending. For live dependencies, revoking required source access also blocks retrieval. Shared snapshots remain readable under their own grant without exposing private source metadata. Superseding a source marks dependent content for review and excludes it from ordinary recall.
  - id: RETRY
    scenario: Race expiry or withdrawal against late publication, approval and unarchive. None resurrects the ineligible content or resets its policy deadline; a fresh authorized publication cannot expose an erased old revision.
---

## Requirement

YAKER must enforce explicit space/entry retention policies and current authorization on every content path, preserve lifecycle denials across restore and track registered derivations. Report logical unavailability separately from physical erasure, backup expiry and copies held outside YAKER.

## Rationale

Expiry, restored backups and derived summaries can otherwise retain access to context that the owner intended to remove.
