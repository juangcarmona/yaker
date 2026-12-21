---
title: Cross-cutting concepts
arc42-section: "08"
description: Concepts and rules that affect multiple building blocks.
---

# 8. Cross-cutting concepts

## Domain model

Use `(consumer, domain, source key)` as the source identity. Keep immutable revisions, their input digest and reference, a current pointer and a generation that fences late work. A passage belongs to a revision and has an ordinal and original span. A vector belongs to a passage and an index generation. Include scope in keys, joins, job leases and uniqueness checks. A repeated operation cannot create a second visible copy.

### Embeddings contract

Configure the base URL including the API version, authentication mechanism and secret reference, model identifier, immutable model revision or operator profile, document/query input conventions and expected dimensions. The initial subset is a bearer-authenticated `POST` to the base URL plus `/embeddings`, with JSON `model` and `input` (a nonempty array of strings, including a one-element query). Expect float arrays by default. Do not assume support for `dimensions`, batch size, token limits or provider-specific extensions.

Bind each immutable profile to those encoding settings. Record its ID and dimensions on each scoped index generation. The first time a profile runs, YAKER embeds a fixed document and a fixed query and records both vectors. At startup and every 30 seconds it embeds them again and compares the result with the recorded vectors. A cosine similarity below 0.99 for either one marks the route as changed. For each reply require the expected model identity or explicitly mapped alias, one `data` entry for every input, unique in-range `index` values, finite nonzero vectors of the recorded length and no missing or extra entries. Restore order by `index`. Do not pad, truncate or silently accept a different model.

Before storing or comparing, check both profile ID and dimensions against the target generation. Equal lengths do not establish compatibility. An API alias cannot prove an unreported provider revision. Require a pinned upstream revision or an operator-controlled immutable mapping, and stop semantic operations on suspected drift until the route is verified or [the index is rebuilt](../06-runtime-view/README.md). While the route is marked as changed, semantic search answers `503 embedding_incompatible` and publications fail with a retryable `embedding_route_changed`. Text search keeps working. An unreachable route at startup leaves the state unverified rather than stopping the service.

| Boundary response | Behavior |
| --- | --- |
| Invalid input, `400`, `401`, `403` or unsupported model | Stop. Classify input versus route configuration; alert the operator for route faults. Never relay provider authentication errors as caller errors. |
| Timeout, `408`, `429` or `5xx` | For jobs, allow at most two retries after the first attempt with exponential backoff and jitter. Respect `Retry-After` up to 30 seconds. Interactive search makes one attempt, bounded by its own timeout, and then fails with `503`. |
| Malformed success, unexpected model, profile or length | Reject the whole batch before publication or comparison. Mark the operation failed and report a compatibility error. |

The integration tests use a fake endpoint that can go down, refuse the input, return the wrong length or reply in the name of another model. The [development evaluation](../../evaluation/qr-retrieval-2026-12-20/follow-up-2026-12-21.md) used BGE-M3 and recorded the model, batching settings, input limits and relevance results. The intended production capacity must still be qualified. Record the route revision, observed response shape and safe error mapping, never secrets or real documents.

## Security and privacy

Verify issuer, audience, signature and expiry of external access tokens with maintained middleware. Map the authenticated client to a consumer and allowed domain/action pairs. Use explicit scoped predicates before ranking. PostgreSQL row-level security remains a possible second boundary with transaction-local identity and a non-bypass role; the first engine does not use it. Test connection reuse. A scope grant cannot express document-specific permissions.

The [development integration with DomusMind](../../integrations/domusmind-keycloak.md) uses Keycloak service tokens. Its separate publisher and reader identities are mapped using the verified `azp` claim, with the development-specific issuer and audience and a live JWKS URL. The consumer backend owns the client credentials, which are distinct from its browser authentication and from Yaker's embedding provider credentials. The grants continue to determine which consumer, domain and action are authorized. The loopback development issuer is isolated from the shared household identity deployment.

Treat document text, references, queries and vectors as sensitive. Send only the necessary text to an approved endpoint. Keep provider secrets independent of consumer credentials and prohibit caller-controlled routes. The operator of each deployment approves the endpoint and answers for the text sent to it. Erasure and backup expiry periods are optional; without them withdrawn data stays stored but hidden.

## Configuration

Read limits, split profiles and retention periods once at startup from `YAKER_*` environment variables, with documented defaults: 1 MiB per document format, 2,000 code points per query, at most 20 results and five by default. Refuse to start on a zero or negative value, a default result count above the maximum or a profile for an unsupported format. Name the setting and exit with code 2. Settings apply to the whole deployment; limits per consumer or domain need a product change. The [example settings](../../../infra/config/yaker.example.env) list every variable.

## Observability and operations

Track request and operation IDs, outcome codes, queue age, lease expiry, dependency latency, retry counts, profile mismatches and publication lag. Avoid recording payloads, bearer tokens, source URLs or embedding arrays. Bound queues and admission per scope. Reject overload explicitly instead of accepting jobs that cannot be persisted.

The engine writes structured logs, as text or JSON, and can export bounded HTTP metrics and traces over OTLP. Each request logs its request ID, method, route, status and duration, and the worker logs job failures, changes in the route state and purges. The telemetry adapter exports route and dependency metadata without request bodies or authentication material.
