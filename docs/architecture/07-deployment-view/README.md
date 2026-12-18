---
title: Deployment view
arc42-section: "07"
description: Infrastructure and environment mapping for the system.
---

# 7. Deployment view

## Infrastructure overview

Consider a single Rust process behind a TLS ingress. It would run the API and a bounded indexing loop with separate database connection budgets. Keep PostgreSQL and its backups private. Only the embedding adapter may send inputs to the configured endpoint. A gateway such as LiteLLM could front that endpoint, but the same service must work without one.

## Deployment mapping

| Boundary | Operator supplies | Failure behavior |
| --- | --- | --- |
| Service | Trusted issuer, audience, grants, database credentials, concurrency limits and timeouts. Size limit per format, query length, maximum and default result counts, passage size and overlap per format. Optional erasure and backup expiry periods. | Refuse to start with an invalid setting and name it. On restart, reclaim expired job leases. Do not assume exactly-once execution. |
| Database | PostgreSQL with the required pgvector version, storage and a tested restore policy | If visibility or permissions cannot be checked, fail the request. Never acknowledge a write before commit. |
| Embedding route | Approved TLS URL, authentication secret reference, model, profile and dimensions | Bound outbound requests. Keep text search available during an embedding outage. |

This topology has a single service failure domain. A second process or separate worker pool needs evidence of contention or an availability requirement. After a restore, reconcile withdrawals against the source of record and verify profile metadata before reopening reads. Without a trustworthy reconciliation point, rebuild the affected scope.
