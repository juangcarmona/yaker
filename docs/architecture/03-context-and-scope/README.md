---
title: System scope and context
arc42-section: "03"
description: The system boundary, its users, and its external interfaces.
---

# 3. System scope and context

## Business context

Publishers push the bytes they are allowed to share. YAKER never follows a submitted link. Search clients decide how to open the reference, present the passage and authorize their own users. Operators select an approved embedding route; callers cannot supply an endpoint, profile or raw vector.

```mermaid
flowchart LR
  accTitle: YAKER trust boundaries
  accDescr: Publishers and readers use the YAKER API. YAKER verifies identity, keeps scoped state in private storage and sends approved text to the embeddings endpoint.
  P[Publisher] -->|Source, revision, reference or withdrawal| Y[YAKER]
  C[Search consumer] -->|Domain, query and mode| Y
  Y -->|Ranked excerpts and source locations| C
  I[External issuer] -->|Verification keys and identity claims| Y
  Y -->|Approved text inputs over TLS| E[Embeddings endpoint]
  E -->|Indexed vectors or error| Y
  Y -->|Scoped state, jobs and search| D[(Private PostgreSQL)]
```

## Technical context

The contract under `/v1/domains/{domain}`, as the first engine implements it:

| Interaction | Success | Important distinction |
| --- | --- | --- |
| `PUT /sources/{key}` with `revision`, `mediaType`, `text`, optional `reference` and `expectedRevision` | `202` with an operation ID, or the existing operation for an identical retry | Require create-only (`expectedRevision: null`) or expected-revision semantics. Acceptance is not readiness. |
| `GET /operations/{id}` | `200` with state, active revision and a safe failure reason when relevant | Require write access to this scope. Hide foreign IDs like unknown IDs. |
| `POST /search` with `query`, `mode` and optional `limit` | `200` with ordered `results`, possibly empty | Each item carries `text`, `sourceKey`, `revision`, `reference`, `startLine` and `endLine`. No answer or prompt. |
| `DELETE /sources/{key}?expectedRevision={revision}` | `204` after visibility changes commit | Repeating a completed withdrawal cannot remove a newer revision. |

`GET /health/live` and `GET /health/ready` sit outside the versioned path and need no token.

Validate identity before looking up resources. Use `401` for missing or invalid authentication, `403` for a denied action or domain, `404` for unknown scoped IDs, `409` for conflicting state, `413` for excess size, `415` for unsupported media, `422` for invalid input and `429` for local capacity limits. Use `503` for unavailable dependencies or incompatible semantic configuration. Errors carry a stable code, retryability and request ID, never raw upstream messages. Add optional fields within v1; incompatible changes require a new major contract.
