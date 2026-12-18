<!-- pdac-scope: none reason="Work items only; product behavior is bound in the proposal and specs" -->

# Tasks

## 1. Workspace

- [x] 1.1 Add the Cargo workspace, the engine crate and ignore build output
- [x] 1.2 Add settings loading with startup validation and unit tests

## 2. Storage and indexing

- [x] 2.1 Add the PostgreSQL schema with pgvector
- [x] 2.2 Add the line-aware passage splitter
- [x] 2.3 Add the OpenAI-compatible embeddings client with reply validation
- [x] 2.4 Add publication, withdrawal and search queries
- [x] 2.5 Add the withdrawal journal and its replay at startup
- [x] 2.6 Add the indexing worker, generation rebuilds and the erasure task

## 3. Interface

- [x] 3.1 Add token verification and grants
- [x] 3.2 Add the HTTP API, error envelope and health endpoints
- [x] 3.3 Wire startup, background tasks and graceful shutdown

## 4. Verification

- [x] 4.1 Add integration tests against PostgreSQL and a fake embeddings endpoint
- [x] 4.2 Add a Rust CI workflow with format, lint and tests
- [x] 4.3 Add the container image and a local Compose file

## 5. Documentation

- [x] 5.1 Document running, settings and the API in the README
- [x] 5.2 Record actual results in docs/verification.md and update the architecture where settings changed
