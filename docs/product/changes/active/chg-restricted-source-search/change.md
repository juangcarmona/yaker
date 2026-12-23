---
id: CHG-RESTRICTED-SOURCE-SEARCH
type: product-change
title: 'Search an explicitly authorized set of source revisions'
status: draft
base-revision: 'b64b7c78aeaf868ea4b87c2a16414c796b27b6e0'
operations:
  add:
    - BR-RESTRICTED-SOURCE-REVISIONS
  modify:
    - BR-ISOLATION
    - UC-SEARCH
    - FR-TRACEABLE-SEARCH
  remove: []
unaffected:
  - id: BC-RETRIEVAL
    cause: BR-ISOLATION
    relationship: applies-to
    digest: sha256:80ef46c2c352aaabc70c6c8d1cf66d6c5a68a0c2a54e56fc14c46623d4946095
    cause-digest: sha256:872893c415f28d9b7ca4b314026ef92157c73045bfbcb8a5855fe2e3e8c4ffff
    reason: "Retrieval still owns indexing and search within a consumer and domain. Application authorization and source custody remain upstream."
  - id: BC-RETRIEVAL
    cause: BR-RESTRICTED-SOURCE-REVISIONS
    relationship: applies-to
    digest: sha256:80ef46c2c352aaabc70c6c8d1cf66d6c5a68a0c2a54e56fc14c46623d4946095
    cause-digest: sha256:8139da8dadc56c3f73ab1b6509aa69485aa99027e7a377244c27e5ca8db25494
    reason: "Retrieval still owns indexing and search within a consumer and domain. Application authorization and source custody remain upstream."
  - id: FR-SOURCE-LIFECYCLE
    cause: BR-ISOLATION
    relationship: derived-from
    digest: sha256:6cc896a8e20268c3ad5e48aac72f0776bb712ae92a32e1d3160fad056bb01b96
    cause-digest: sha256:872893c415f28d9b7ca4b314026ef92157c73045bfbcb8a5855fe2e3e8c4ffff
    reason: "Publication, active revision and withdrawal rules still operate within writer grants."
  - id: JRN-FIND-EVIDENCE
    cause: UC-SEARCH
    relationship: steps[].use-case
    digest: sha256:d4296608787fbe9df78e05f2cb684b7212c01d616a68ce6d57a9d321c5d55eb5
    cause-digest: sha256:43e8caf975e1dd68ce1e1b0f729ae9f309de2c32fb4a507d09f98785893e2483
    reason: "The reader still retrieves verifiable evidence. A uniform handbook remains supported by the same journey."
  - id: QR-RETRIEVAL
    cause: UC-SEARCH
    relationship: applies-to
    digest: sha256:92836d5a1c37027a9a7a86e8fc5c51e94c036a5a4f899723770ba96ffa753e33
    cause-digest: sha256:43e8caf975e1dd68ce1e1b0f729ae9f309de2c32fb4a507d09f98785893e2483
    reason: "The existing public evaluation threshold still describes relevance. The restricted collection needs separate authorization and performance evidence."
  - id: UC-PUBLISH
    cause: BR-ISOLATION
    relationship: governed-by
    digest: sha256:8e64ee1391a5b9956ccd468e28eb641406f888d61280f67faecb3d1f59799dc9
    cause-digest: sha256:872893c415f28d9b7ca4b314026ef92157c73045bfbcb8a5855fe2e3e8c4ffff
    reason: "Publish still authorizes the writer and creates an indexed revision. Reader assertions apply only to search."
  - id: UC-WITHDRAW
    cause: BR-ISOLATION
    relationship: governed-by
    digest: sha256:b767f4f55bb08467f24bc6741601ed83dd130efbb350b2acce10810dd80785d9
    cause-digest: sha256:872893c415f28d9b7ca4b314026ef92157c73045bfbcb8a5855fe2e3e8c4ffff
    reason: "Withdrawal still checks the writer grant and removes the revision from search across all eligible audiences."
---

## Problem

The collection contract assumes every reader in a domain can see every source. A trusted source application needs to search a collection containing different audiences without revealing excluded passages or letting them influence top results.

## Intended Product Outcome

Preserve consumer and domain isolation. A consumer operating a restricted collection may search only an explicitly authorized set of source revisions. The consumer's authorized application remains responsible for deciding access to originals and acting on current end-user permissions.

## Rationale

A client identity authenticates an application and has no information about per-document consent. Filtering displayed hits after ranking distorts recall and can disclose information about excluded sources.

## Affected Product Areas

Search and isolation in the Retrieval context. Existing uniformly readable collections retain their current contract.

## Open Questions

Agree the source-revision contract and limits with the application owner. Compare isolated timings with expected collection sizes, passage counts and concurrency in the pilot. Verify the reader identity, embedding route and restore procedure in the target environment.

## Product Acceptance

In a restricted collection, missing scope is denied, empty scope returns no matches, and stale or withdrawn revisions never appear. With an authorized near match and an excluded exact match, both search modes rank only authorized current revisions. A colliding source key in another consumer or domain never appears. Uniform collections preserve their existing behavior.

The pilot requires a shared contract with its source application and evidence from the target identity environment. After restoring a backup taken before withdrawal, verify that the withdrawn revision cannot be retrieved by either search mode and that the application denies the original when a human grant has been revoked.

## Qualification Evidence

The [isolated Documents pilot](../../../../integrations/domusmind-documents-pilot.md) exercised the candidate with separate service credentials, synthetic Spanish text and a real local embedding route. It verified revision citations, replacement, withdrawal, restore and text search during a model outage. A withdrawal confirmed before a first publication settles also survives late delivery and restore. The scope budgets, human authorization journey and household rollout still need product review and target-environment evidence.

## Out of Scope

End-user accounts, shared cross-consumer collections, ownership of originals, grant administration for external applications and new search modes.

## Delivery tracking

<https://github.com/juangcarmona/yaker/issues/6>
