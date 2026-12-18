# Keep publication and retrieval in one service

Status: Proposed, 2026-12-18. Traces to [FR-SOURCE-LIFECYCLE](../../product/changes/active/chg-initial/proposed/requirements/functional/fr-source-lifecycle.md) and [FR-TRACEABLE-SEARCH](../../product/changes/active/chg-initial/proposed/requirements/functional/fr-traceable-search.md).

## Context

Corrections and withdrawals affect both search modes. Sentra's [separate worker and query server](../04-solution-strategy/README.md) address heavy model dependencies. Remote embeddings change that tradeoff.

## Proposal

Try a Rust service with Axum handling the versioned API and Tokio scheduling bounded background work. Use SQLx for explicit PostgreSQL transactions. Keep publication state, jobs, text search and pgvector data in the same database. For the trial, use exact scoped search and one active generation per collection. Confirm extension support for the selected dimensions and distance operator.

## Alternatives and consequences

Synchronous publication avoids leases but makes a client wait through every embedding batch and complicates retries. Separate workers, a broker and a vector store allow independent scaling but introduce another consistency boundary at deletion. A shared database simplifies atomic visibility at the cost of resource contention and extension dependence.

Reconsider the process boundary if ingestion exhausts the search budget despite bounded concurrency. Revisit exact search if measured latency on the approved corpus misses an agreed target. Neither target nor measurements exist yet.
