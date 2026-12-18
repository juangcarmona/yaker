---
title: Solution strategy
arc42-section: "04"
description: Fundamental decisions and strategies that shape the architecture.
---

# 4. Solution strategy

## Technology decisions

Sentra's [ADR 011](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/docs/arc42/adr/011-modularize-rag.md) separates heavy Python model dependencies from the conversation API. YAKER can preserve that separation without assuming the same deployment.

| Reference | Proposed difference | Tradeoff to test |
| --- | --- | --- |
| `sentra-rag`, `sentra-rag-server` and `sentra-rag-worker` share retrieval logic across processes. RabbitMQ carries indexing work. | Share Rust retrieval logic between HTTP handlers and a bounded in-process worker. Persist jobs in the same database as source revisions. | Fewer moving parts, but ingestion and queries compete for resources. Measure query latency during a rebuild. |
| Sentence Transformers supplies embeddings; ChromaDB serves vectors alongside PostgreSQL metadata. | Send text through a narrow embeddings adapter. Evaluate SQLx and PostgreSQL for transactions, text search and pgvector cosine distance. | One visibility boundary simplifies correction and deletion. Endpoint privacy, extension availability and filtered search cost need evidence. |
| [RAGQueryService](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/core/sentra-rag/sentra_rag/services/rag_service.py) separates document search from context formatting. | Return passages with revision and location. Leave token budgets, formatting and chat to the consumer. | Clients do more presentation work but need no Sentra runtime or shared schema. |

## Top-level decomposition

Axum could keep HTTP extraction and rejection handling at the edge. Tokio could schedule I/O, deadlines and bounded worker concurrency in one process. Neither should own scope or visibility rules. SQLx gives explicit transaction control but makes PostgreSQL queries and extension types part of the storage adapter. Validate these choices against [the proposed decisions](../09-architecture-decisions/README.md) before committing to a stack.

## Quality realization

Start with explicit text and semantic modes. Use PostgreSQL full-text ranking plus literal identifier matching for hyphenated codes. Compare exact cosine distances over the authorized, current set first. Apply a stable tie-break by source key, revision and passage position. Approximate indexes, rank fusion, relationship search and structured queries need measured shortcomings or a real consumer requirement.
