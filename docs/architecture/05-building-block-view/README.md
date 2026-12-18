---
title: Building block view
arc42-section: "05"
description: The static decomposition of the system into building blocks.
---

# 5. Building block view

## Level 1: system

One Rust service, [src/engine](../../../src/engine/), owns the searchable copy. Only its HTTP boundary is public to consumers. A private database and a separately operated embeddings endpoint are the only data dependencies; identity verification also needs trusted issuer configuration.

## Level 2: building blocks

| Boundary | Owns | Must not do | Code |
| --- | --- | --- | --- |
| HTTP and authorization | Authenticate, check domain and operation grants, validate sizes and map errors | Trust a consumer ID in the body or expose a database row as the public contract | `api.rs`, `auth.rs`, `error.rs` |
| Source lifecycle | Conditional revisions, idempotent receipts, visibility and withdrawal | Publish work without checking the current source generation | `store.rs`, `journal.rs` |
| Indexing worker | Lease jobs, split text with original positions, obtain and validate document vectors | Hold a database transaction open across a network call | `worker.rs`, `split.rs` |
| Retrieval | Choose the requested mode, verify the active generation, rank and return original spans | Format prompts or filter a global top list after ranking | `api.rs`, `store.rs` |
| Storage adapter | Enforce scoped keys, atomic transitions, isolation and text/vector queries | Share a connection's previous authorization context | `store.rs`, `migrations/` |
| Embeddings adapter | Build requests, enforce profile metadata, validate replies and classify failures | Choose a new model on failure or expose provider credentials | `embeddings.rs` |

`config.rs` reads and validates the settings, and `lib.rs` wires startup and shutdown. Handlers and jobs call the same lifecycle and compatibility rules. Those rules take scoped inputs and depend on storage and embedding contracts. Neither the rules nor the public API import vendor or consumer types. [BR-ISOLATION](../../product/model/business-rules/br-isolation.md) also applies to operation polling and replay.
