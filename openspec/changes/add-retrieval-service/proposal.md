<!-- pdac-scope: cited -->

# Add the retrieval service

## Why

The accepted product model describes a retrieval service that nobody can run yet. `CHG-INITIAL` was applied on 18 December 2026, and the owner authorized building the Minimum Coherent Viable Product against it. This change delivers that first engine. It adds no product behavior beyond the model.

## What Changes

- A Rust service under `src/engine` exposes the versioned API sketched in [the context section](../../../docs/architecture/03-context-and-scope/README.md): publish or replace a source, poll its operation, withdraw it and search by text or meaning.
<!-- pdac:cite id="UC-PUBLISH" digest="sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9" -->
<!-- pdac:cite id="UC-SEARCH" digest="sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793" -->
<!-- pdac:cite id="UC-WITHDRAW" digest="sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9" -->
- Every request is checked against the caller's grants for one collection scope before anything is looked up.
<!-- pdac:cite id="BR-ISOLATION" digest="sha256:de07be628c364e383d7455f8cb8065e5390a7f4f73d0d531d6d998241d103aaa" -->
<!-- pdac:cite id="TERM-SCOPE" digest="sha256:307284826ed36a7e88366ef4d48bd6f4ad6888fcc9464584dc525a498123be00" -->
- Only the current complete revision of a source is searchable, and a withdrawal survives a database restore.
<!-- pdac:cite id="BR-CURRENT-SOURCE" digest="sha256:7f4eb41d234768ba80d394415e5cb7964d1321bca679ac84a1825149323eaad7" -->
<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" -->
- Embeddings come from an operator-configured OpenAI-compatible endpoint. Each index generation records its profile and dimensions, and incompatible vectors are refused.
<!-- pdac:cite id="CON-INDEPENDENCE" digest="sha256:dc18f42c83e7a4be5e9270ad5b8af9849934c9b739ee5211ea419dfa447c52bb" -->
<!-- pdac:cite id="BR-COMPATIBLE-VECTORS" digest="sha256:b991795fa4f1d33f16375ba3f64a24098a7285bcd893b701c3ab43f67b805da1" -->
<!-- pdac:cite id="TERM-EMBEDDING-PROFILE" digest="sha256:8146bb4b688d61f08595e5d02e4500213a85660cd8c8f3aab6d702505ed36c18" -->
- Results carry the excerpt, source key, revision, reference and line range, under the same contract for every consumer.
<!-- pdac:cite id="FR-TRACEABLE-SEARCH" digest="sha256:ac6f2de123b9d316b4fba4fdafcd0f1013617db235f33c9d35f3c70a5bca928e" -->
- Limits, split profiles and retention are deployment settings that are validated at startup.

## Capabilities

### New Capabilities

- `retrieval`: the service contract for publication, withdrawal, scoped authorization, traceable search and embedding compatibility.

### Modified Capabilities

None.

## Impact

Adds a Cargo workspace, a PostgreSQL schema with pgvector, a container image, a local Compose file and a Rust CI workflow. The structure follows the accepted [ADR-0001](../../../docs/architecture/09-architecture-decisions/ADR-0001-retrieval-boundary.md) and [ADR-0002](../../../docs/architecture/09-architecture-decisions/ADR-0002-embedding-profiles.md). The runtime flows are in [the runtime view](../../../docs/architecture/06-runtime-view/README.md), and the settings, embeddings contract and security rules are in [the cross-cutting concepts](../../../docs/architecture/08-crosscutting-concepts/README.md). No consumer, Sentra component or gateway is required.

Impacted artifacts: UC-PUBLISH, UC-SEARCH, UC-WITHDRAW, BR-ISOLATION, BR-CURRENT-SOURCE, BR-COMPATIBLE-VECTORS, FR-SOURCE-LIFECYCLE, FR-TRACEABLE-SEARCH, CON-INDEPENDENCE, TERM-SCOPE and TERM-EMBEDDING-PROFILE.

`prodshape impact` also reaches the following, which were checked and left out:

- QR-RETRIEVAL: this change makes the trial possible but does not run it. The frozen corpus, the labelled questions and the measurement need their own work.
- JRN-FIND-EVIDENCE: it illustrates the need and adds no behavior.
- ACT-PUBLISHER, ACT-READER and BC-RETRIEVAL: they name who acts and where, and add no behavior.

## Interpretations for review

These readings fill gaps in the model without contradicting it. The owner should confirm them.

- An identical retry of a publication that failed with a retryable reason puts the same operation back to work. Any other identical retry returns the operation as it stands.
- The service holds one embedding route. After a profile change, semantic search in a collection reports that it is rebuilding until the new generation is complete. Text search keeps working.
- YAKER can erase withdrawn content after a configured period. Backup expiry is set in the operator's backup tooling, because YAKER does not take backups.
- The same erasure period also applies to replaced and failed revisions, which no search can reach. The model mentions only withdrawn content.
- Restore protection depends on a withdrawal journal that the operator keeps outside the database backups.

No product-definition drift was found. The open cross-language question in `CHG-INITIAL` is not addressed here.
