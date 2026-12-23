---
id: CHG-PERMANENT-SOURCE-RETIREMENT
type: product-change
title: Permanently retire a published source identity
status: draft
base-revision: 'b64b7c78aeaf868ea4b87c2a16414c796b27b6e0'
operations:
  add:
    - UC-RETIRE-SOURCE
  modify:
    - FR-SOURCE-LIFECYCLE
  remove: []
---

## Problem

A source owner can delete an original permanently, yet a publisher can submit a fresh revision under the same source key after an exact withdrawal. An older restore or a new extraction profile can exercise that path.

## Intended Product Outcome

A publisher can permanently retire one exact source identity. The retired identity stays unavailable in search and cannot accept a publication under any revision. A different source identity may still be published.

## Rationale

Applications need a durable retrieval-side confirmation even when publication was pending or its admission was uncertain. They retain responsibility for the original and the human permissions that govern it.

## Affected Product Areas

Publication, withdrawal, retrieval and backup recovery in the Retrieval context.

## Open Questions

None.

## Product Acceptance

A retirement can precede the first publication. A retry confirms the same outcome. Delayed or fresh revisions and interrupted indexing cannot revive the source. Recovering a database from before retirement with the current independent retirement record preserves the result. The same key in another publisher namespace or domain is unaffected. Exact revision withdrawal still permits later publication under a fresh revision when its normal preconditions hold.

## Out of Scope

Original-file deletion, human permissions, backup expiry, implementation and rollout.

## Delivery tracking

<https://github.com/juangcarmona/yaker/issues/6>
