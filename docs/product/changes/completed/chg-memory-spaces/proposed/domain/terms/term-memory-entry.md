---
id: TERM-MEMORY-ENTRY
type: domain-term
title: Memory entry
status: draft
defined-in: BC-RETRIEVAL
uses-terms: [TERM-MEMORY-SPACE]
---

## Definition

A stable entry identity in exactly one memory space, with immutable content revisions and separately versioned lifecycle metadata. YAKER holds the authoritative published memory text and its metadata. An external reference may identify supporting evidence; it does not replace the stored text or authorize YAKER to fetch another system.

## Required metadata

Each entry records its space, kind, content revision, authenticated author, creation/update timestamps and provenance. Optional verified agent/instance/session associations, evidence references, relation targets and expiry are recorded when applicable. Kinds are note, handoff, decision and result. Body text cannot override these fields. Relationships to another entry name its space, identity and revision and cannot grant access to it.

A relation declares whether it is an informational evidence reference, a live required dependency or an explicitly shared snapshot. Informational references do not imply complete dependency tracking. A shared snapshot requires source sharing authority and its own space read grant; the recipient does not need access to the private original. Internal provenance links remain available for lifecycle enforcement, but returned metadata cannot disclose private source identifiers or references without authorization.

## Separate dimensions

Content readiness, decision/result validity, ordinary visibility and physical retention are distinct. A decision can be accepted and archived; a ready note is not an accepted decision. A model-generated statement is attributed to its publisher and remains unapproved until an authorized acceptance action.

## Concurrency

Mutations identify the expected content revision and lifecycle version they depend on. Replayed requests are idempotent; stale mutations fail without changing content, approval or relations. Source edits cannot carry acceptance forward to changed text.

## Distinguish From

A search passage, a generated answer or an external evidence reference. One stored entry can produce several passages, but direct reading returns its complete exact authorized text.

## Usage

A result proposal retains its identity when accepted; its content revision and approval record remain explicit. A body edit creates a new proposal rather than silently editing accepted knowledge.
