---
id: BR-ISOLATION
type: business-rule
title: Authorize every operation in its explicit scope
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-SCOPE, TERM-MEMORY-SPACE]
---

## Rule

YAKER derives the consumer and acting identity from verified authentication. Legacy document access keeps its existing domain/action grants: read permits search; write permits publication, operation status and withdrawal. No new memory space becomes reachable through an existing legacy grant.

Explicit memory spaces require both an authorized consumer/domain boundary and current space action permission. Reading current entries/search/listing, reading retained history/drafts, writing content, managing spaces/memberships, approving knowledge, acknowledging a handoff and erasing retained content are distinct authorities. A grant must not infer the others. Creation requires delegated authority within the consumer/domain. Shared access is a named grant within that consumer, never a public flag or an inferred relationship between agents.

Management may grant only actions it is authorized to delegate. Revocation affects all subsequent search, direct reads, listing, history, manifest access and lifecycle calls, including known references. A publisher cannot widen permissions through submitted metadata. Denial reveals no foreign source existence, identifiers, counts, excerpts or ranking effects. Lifecycle metadata and receipts are subject to the same scope checks as content.

## Rationale

A shared handoff must expose only its deliberately shared context. A runtime identifier or a known revision is not an authorization credential.

## Examples

A writer cannot accept its own proposal unless separately granted approval. A handoff recipient cannot inspect the sender's private session. Two agents can read the same team decision space without sharing their private notes. An unrelated consumer's identical domain and space names affect neither access nor ranking.

## Exceptions

None. An explicit space has uniform content readership; document-specific grants and cross-consumer sharing require another product change. References to other spaces are checked separately and never inherit the referring space's grants.
