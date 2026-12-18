<!-- pdac-scope: cited -->

# Retrieval

## Purpose

Lets independent applications publish, withdraw and search plain-text and Markdown sources in isolated collections, and returns excerpts a reader can trace back to the exact revision.

## ADDED Requirements

### Requirement: Authorize every operation in one collection scope

The service SHALL authorize each request for exactly one collection scope from the caller's verified identity and configured grants, before it reads or changes any source. Read access SHALL permit search only. Publication, operation status and withdrawal SHALL require write access. A denied request SHALL change no state and SHALL disclose no source, revision, count or operation detail.

<!-- pdac:cite id="BR-ISOLATION" digest="sha256:24636074dbea2f96804d2f54fd430fec7b10c9a56613e87c432b444b12516e0b" -->
<!-- pdac:cite id="TERM-SCOPE" digest="sha256:11cc05e7bab195a9e5e625d71b05286fa515186163b52203eda84d160b5f73be" -->
<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" anchor="DENY" -->
<!-- pdac:cite id="FR-TRACEABLE-SEARCH" digest="sha256:ac6f2de123b9d316b4fba4fdafcd0f1013617db235f33c9d35f3c70a5bca928e" anchor="SCOPE" -->

#### Scenario: Read access cannot change state

- **WHEN** a client with read access alone tries to publish, read an operation or withdraw
- **THEN** the service refuses with a forbidden error and the collection is unchanged

#### Scenario: Colliding keys stay apart

- **WHEN** two consumers publish the same source key in domains with the same name
- **THEN** each client's search and operation lookups return only its own collection's data

### Requirement: Accept only bounded UTF-8 text

The service SHALL accept `text/plain` and `text/markdown` sources only, SHALL measure size in UTF-8 bytes against the limit configured for that format, and SHALL reject invalid UTF-8, blank text and unsupported formats before any processing. The service SHALL refuse to start when a configured limit is zero or negative.

<!-- pdac:cite id="UC-PUBLISH" digest="sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9" -->
<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" anchor="SIZE" -->

#### Scenario: Default size boundary

- **WHEN** a writer publishes text of exactly 1 MiB, then text one byte longer, with default limits
- **THEN** the first is accepted and the second is rejected as too large

#### Scenario: Unsupported input

- **WHEN** a writer publishes invalid UTF-8 or a PDF
- **THEN** the service rejects it without creating a revision

### Requirement: Publish and replace without duplicates or partial results

The service SHALL treat a source key and revision as one publication, SHALL return the existing operation for an identical retry, and SHALL refuse reuse of a revision with different content. A replacement SHALL become searchable only when it is complete, and the previous revision SHALL remain the searchable one until then and after any failure.

<!-- pdac:cite id="UC-PUBLISH" digest="sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9" -->
<!-- pdac:cite id="BR-CURRENT-SOURCE" digest="sha256:b809774f376afc12c8b6277298c57da625f58961ef76640a9b1323a1025565d6" -->
<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" anchor="REPLACE" -->

#### Scenario: Identical retry

- **WHEN** a writer submits the same publication three times
- **THEN** one operation exists and every reply names it

#### Scenario: Failed replacement

- **WHEN** a replacement fails during indexing
- **THEN** text and semantic search return passages from the first revision only

#### Scenario: Stale precondition

- **WHEN** a writer replaces a source while expecting a revision that is no longer current
- **THEN** the service refuses with a conflict and leaves the current revision searchable

### Requirement: Withdraw permanently

The service SHALL remove a withdrawn source from both search modes at once, SHALL stop any pending publication of it from becoming searchable, and SHALL keep the withdrawal in force after the database is restored from an earlier backup.

<!-- pdac:cite id="UC-WITHDRAW" digest="sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9" -->
<!-- pdac:cite id="BR-CURRENT-SOURCE" digest="sha256:b809774f376afc12c8b6277298c57da625f58961ef76640a9b1323a1025565d6" -->
<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" anchor="WITHDRAW" -->
<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" anchor="RESTORE" -->

#### Scenario: Withdrawal during replacement

- **WHEN** a writer withdraws a source while a replacement is still indexing, and the indexing then finishes
- **THEN** neither search mode returns any passage from that source

#### Scenario: Restore after withdrawal

- **WHEN** the operator restores a backup taken before a withdrawal and the service starts again
- **THEN** neither search mode returns the withdrawn source

### Requirement: Erase withdrawn content after the retention period

When the operator configures an erasure period, the service SHALL erase the text, reference and vectors of withdrawn revisions once that period has passed. Without a period, the service SHALL keep that material stored and SHALL never return it in a search.

<!-- pdac:cite id="FR-SOURCE-LIFECYCLE" digest="sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96" anchor="RETAIN" -->

#### Scenario: Period elapsed

- **WHEN** an erasure period is set and it has passed since a withdrawal
- **THEN** the withdrawn text and its vectors are no longer stored

#### Scenario: No period

- **WHEN** no erasure period is set
- **THEN** withdrawn text stays stored and no search returns it

### Requirement: Return traceable results within configured limits

Search SHALL return only passages from the current revisions of the caller's collection. Each result SHALL carry its excerpt, source key, revision, reference and line range. The service SHALL enforce the configured query length in code points and the configured result counts, and SHALL refuse to start when a limit is zero or negative or when the default count exceeds the maximum.

<!-- pdac:cite id="UC-SEARCH" digest="sha256:dcedc59aaee6f63f4afdfb29be91b18c9f60f9b6e7f733b6e8f3a5bc5d3d3793" -->
<!-- pdac:cite id="BR-CURRENT-SOURCE" digest="sha256:b809774f376afc12c8b6277298c57da625f58961ef76640a9b1323a1025565d6" -->
<!-- pdac:cite id="FR-TRACEABLE-SEARCH" digest="sha256:ac6f2de123b9d316b4fba4fdafcd0f1013617db235f33c9d35f3c70a5bca928e" anchor="LIMIT" -->

#### Scenario: Default limits

- **WHEN** a reader searches with 2,000 code points and 20 results, then with 2,001 code points, zero results or 21 results
- **THEN** the first request succeeds and each of the others is rejected as invalid

#### Scenario: Trace a result

- **WHEN** a reader receives a result
- **THEN** the excerpt equals the text between its first and last line in the named revision

### Requirement: Compare only compatible embeddings

The service SHALL obtain embeddings from the configured OpenAI-compatible endpoint, SHALL record the embedding profile and dimensions of each index, and SHALL refuse to store or compare a vector whose profile or length differs from that index. A profile change SHALL rebuild the index from stored sources before semantic search uses it.

<!-- pdac:cite id="BR-COMPATIBLE-VECTORS" digest="sha256:b991795fa4f1d33f16375ba3f64a24098a7285bcd893b701c3ab43f67b805da1" -->
<!-- pdac:cite id="TERM-EMBEDDING-PROFILE" digest="sha256:8146bb4b688d61f08595e5d02e4500213a85660cd8c8f3aab6d702505ed36c18" -->
<!-- pdac:cite id="CON-INDEPENDENCE" digest="sha256:dc18f42c83e7a4be5e9270ad5b8af9849934c9b739ee5211ea419dfa447c52bb" -->
<!-- pdac:cite id="FR-TRACEABLE-SEARCH" digest="sha256:ac6f2de123b9d316b4fba4fdafcd0f1013617db235f33c9d35f3c70a5bca928e" anchor="PROFILE" -->

#### Scenario: Wrong length

- **WHEN** the endpoint returns vectors of a different length from the recorded dimensions
- **THEN** the publication fails without becoming searchable, and a semantic search fails without comparing vectors

#### Scenario: Other model

- **WHEN** the endpoint reports a model other than the configured one
- **THEN** the service refuses the vectors

### Requirement: Keep text search available during an embedding outage

When the embeddings endpoint is unavailable, semantic search SHALL report a retryable failure, and text search SHALL keep returning current passages.

<!-- pdac:cite id="BR-COMPATIBLE-VECTORS" digest="sha256:b991795fa4f1d33f16375ba3f64a24098a7285bcd893b701c3ab43f67b805da1" -->
<!-- pdac:cite id="FR-TRACEABLE-SEARCH" digest="sha256:ac6f2de123b9d316b4fba4fdafcd0f1013617db235f33c9d35f3c70a5bca928e" anchor="OUTAGE" -->

#### Scenario: Outage

- **WHEN** the endpoint is down and a reader searches for a known identifier in text mode and in semantic mode
- **THEN** text mode finds the identifier and semantic mode reports that embeddings are unavailable
