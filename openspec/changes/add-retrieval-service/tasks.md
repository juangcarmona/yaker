<!-- pdac-scope: none reason="Work items only; product behavior is bound in the proposal and specs" -->

# Tasks

## 1. Workspace

- [ ] 1.1 Add the Cargo workspace, the engine crate and ignore build output
- [ ] 1.2 Add settings loading with startup validation and unit tests

## 2. Storage and indexing

- [ ] 2.1 Add the PostgreSQL schema with pgvector
- [ ] 2.2 Add the line-aware passage splitter
- [ ] 2.3 Add the OpenAI-compatible embeddings client with reply validation
- [ ] 2.4 Add publication, withdrawal and search queries
- [ ] 2.5 Add the withdrawal journal and its replay at startup
- [ ] 2.6 Add the indexing worker, generation rebuilds and the erasure task

## 3. Interface

- [ ] 3.1 Add token verification and grants
- [ ] 3.2 Add the HTTP API, error envelope and health endpoints
- [ ] 3.3 Wire startup, background tasks and graceful shutdown

## 4. Verification

- [ ] 4.1 Add integration tests against PostgreSQL and a fake embeddings endpoint
- [ ] 4.2 Add a Rust CI workflow with format, lint and tests
- [ ] 4.3 Add the container image and a local Compose file

## 5. Documentation

- [ ] 5.1 Document running, settings and the API in the README
- [ ] 5.2 Record actual results in docs/verification.md and update the architecture where settings changed
