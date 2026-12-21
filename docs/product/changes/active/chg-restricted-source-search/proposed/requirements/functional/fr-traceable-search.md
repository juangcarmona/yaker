---
id: FR-TRACEABLE-SEARCH
type: functional-requirement
title: Return verifiable evidence to independent consumers
status: draft
derived-from: [UC-SEARCH, BR-ISOLATION, BR-COMPATIBLE-VECTORS, BR-RESTRICTED-SOURCE-REVISIONS, CON-INDEPENDENCE]
verification:
  - id: SCOPE
    scenario: Run two independent clients with colliding keys across two consumers and two domains each. No result, count or operation status crosses a grant.
  - id: RESTRICTED
    scenario: A restricted query with stale and current permissions ranks only the explicitly allowed current revisions in both search modes.
  - id: LIMIT
    scenario: With defaults, accept 2,000 code points and 20 results and reject 2,001 code points, zero results and 21 results. With other configured limits the boundaries move with them. A zero or negative limit, or a default count above the maximum, stops YAKER from starting.
  - id: PROFILE
    scenario: Reject same-length vectors from another profile and wrong-length vectors from the right profile on ingestion and search. No incompatible comparison or publication occurs.
  - id: OUTAGE
    scenario: During an embedding outage, semantic requests report failure and explicit text search still finds a known current identifier.
---

## Requirement

YAKER must return only authorized, current excerpts with enough information to locate them in the original revision, using the same contract for every consumer. Restricted collections require an explicit set of source revisions before ranking. The operator sets the query length and result counts for each deployment.

## Rationale

Readers need to distinguish evidence they can check from an unavailable search or an unrelated result.
