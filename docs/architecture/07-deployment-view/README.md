---
title: Deployment view
arc42-section: "07"
description: Infrastructure and environment mapping for the system.
---

# 7. Deployment view

## Infrastructure overview

YAKER runs as one Rust process behind a TLS ingress. The process serves the API, runs a bounded indexing loop, checks the embedding route and purges expired data. Keep PostgreSQL and its backups private. Only the embedding adapter sends text to the configured endpoint. A gateway such as LiteLLM can front that endpoint, but the service works without one.

The repository ships one way to run it:

- [infra/Dockerfile](../../../infra/Dockerfile) builds a release binary and copies it into a distroless image that runs as a non-root user and listens on port 8080.
- [infra/compose.yaml](../../../infra/compose.yaml) starts that image next to `pgvector/pgvector:pg17` on a single host. It keeps the database and the withdrawal journal in two separate volumes.
- [yaker.example.env](../../../infra/config/yaker.example.env) lists every `YAKER_*` setting with its default, and [grants.example.toml](../../../infra/config/grants.example.toml) shows how a client is mapped to a consumer and its domains.

Compose is a starting point for one machine. It does not terminate TLS or manage secrets.

## Deployment mapping

| Boundary | Operator supplies | Failure behavior |
| --- | --- | --- |
| Service | Trusted issuer, audience, signing keys, grants file, database credentials, concurrency and timeouts. Size limit per format, query length, maximum and default result counts, passage size and overlap per format. Optional erasure period. | Refuse to start with an invalid setting, name it and exit with code 2. On restart, reclaim expired job leases. Do not assume exactly-once execution. |
| Database | PostgreSQL with pgvector, storage and a tested restore policy. The first start needs rights to create the `vector` extension, or the operator creates it beforehand. | If visibility or permissions cannot be checked, fail the request. Never acknowledge a write before commit. |
| Embedding route | Approved TLS URL, API key, model, profile and dimensions. Plain HTTP to another host needs `YAKER_EMBEDDINGS_ALLOW_PLAINTEXT=true`. | Bound outbound requests. Keep text search available during an embedding outage. |
| Withdrawal journal | A persistent path, `/var/lib/yaker` in the image, that is not restored together with the database | At startup, replay every recorded withdrawal the database lacks and log a warning if any was missing. |

The service applies its schema migrations at startup. When the configured profile differs from the active one, it builds a new index generation in the background and keeps the old one active until the swap.

This topology has a single service failure domain. A second process or separate worker pool needs evidence of contention or an availability requirement.

## Restore and retention

The journal exists so that a database restore cannot bring back a withdrawn source. Keep it on separate storage, outside the database's backups. After a restore, start the service against the journal, check that it logged the replay and verify profile metadata before you reopen reads. If the journal is lost as well, rebuild the affected scope from the source of record.

YAKER erases hidden revisions once `YAKER_ERASURE_PERIOD` has passed. Without that setting it keeps them hidden and stored, and it logs a warning at every start. Backup expiry belongs to the operator: YAKER cannot reach copies outside its database.
