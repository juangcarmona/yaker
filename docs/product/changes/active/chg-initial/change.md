---
id: CHG-INITIAL
type: product-change
title: 'Find and cite a current passage in a private collection'
status: approved
base-revision: '0000000'
operations:
  add:
    - ACT-PUBLISHER
    - ACT-READER
    - BC-RETRIEVAL
    - TERM-SCOPE
    - TERM-EMBEDDING-PROFILE
    - JRN-FIND-EVIDENCE
    - UC-PUBLISH
    - UC-SEARCH
    - UC-WITHDRAW
    - BR-ISOLATION
    - BR-CURRENT-SOURCE
    - BR-COMPATIBLE-VECTORS
    - CON-INDEPENDENCE
    - FR-SOURCE-LIFECYCLE
    - FR-TRACEABLE-SEARCH
    - QR-RETRIEVAL
  modify: []
  remove: []
---

## Problem

A support application needs to show the passage behind a procedure, even when a reader uses different words from the author. A plausible answer from the wrong handbook, another customer's collection or a superseded revision can be worse than no result.

## Intended Product Outcome

The proposed Minimum Coherent Viable Product (MCVP) lets a publisher maintain a private collection of text and Markdown. An authorized application can look up an exact term or a paraphrase through the same standalone API and show the original passage with a verifiable reference. The application decides what to do with it.

Start with [the handbook journey](proposed/journeys/jrn-find-evidence.md). It ends when the reader can check the source and the publisher can correct or withdraw it.

## Rationale

[Issue #1](https://github.com/juangcarmona/yaker/issues/1) asks for reusable retrieval. Sentra's [search and context operations](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/services/sentra-rag-server/README.md) and [source-labelled excerpts](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/core/sentra-rag/sentra_rag/services/rag_service.py) show an existing consumer need for passages before prompt assembly. A handbook tests both precise identifiers and ordinary questions without requiring a chat system. The returns handbook is an illustration. The first trial uses the PDaC.dev and ProductShape documentation, which the owner can label. It tests the mechanism, not demand from a second consumer.

## Affected Product Areas

- [Publishing and replacement](proposed/use-cases/uc-publish.md), [lookup](proposed/use-cases/uc-search.md) and [withdrawal](proposed/use-cases/uc-withdraw.md).
- [Permissions](proposed/business-rules/br-isolation.md), [revision visibility](proposed/business-rules/br-current-source.md) and [embedding compatibility](proposed/business-rules/br-compatible-vectors.md).
- [Consumer and provider independence](proposed/requirements/constraints/con-independence.md) and [relevance measures](proposed/requirements/quality/qr-retrieval.md).

## Open Questions

- Should a Spanish query find an English passage, and the reverse? The English trial does not depend on the answer.

## Product Acceptance

The owner should be able to walk through a correction, a forbidden lookup and a failed reindex, and say which passage, if any, a reader can see. Review the [source checks](proposed/requirements/functional/fr-source-lifecycle.md), [search checks](proposed/requirements/functional/fr-traceable-search.md) and evaluation set before accepting these targets. No results have been measured. Approval of this proposal, permission to apply it and acceptance of the baseline are separate decisions.

## Out of Scope

Exclude answer generation, prompt formatting, consumer-specific connectors, crawling, PDF/OCR, per-document grants and full interfaces. Per-document access levels, such as private, application-wide or public, may come in a later change. A public level would let another consumer read a source, so it would change [the isolation rule](proposed/business-rules/br-isolation.md). Limits are set per deployment; limits per consumer or domain may also come later. Relationship traversal, structured queries, a graph database and a distributed platform need a demonstrated use case. This proposal neither selects a deployment nor authorizes delivery.
