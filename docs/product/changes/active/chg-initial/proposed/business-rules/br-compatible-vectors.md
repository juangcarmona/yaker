---
id: BR-COMPATIBLE-VECTORS
type: business-rule
title: Compare only compatible embeddings
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-EMBEDDING-PROFILE]
---

## Rule

YAKER must reject a write or comparison if the embedding profile or dimensions are missing or differ from the target index. A profile change requires rebuilding from source before switching readers to the new index.

## Rationale

Vectors with the same length can describe entirely different meanings.

## Examples

An index built with profile A at 768 dimensions accepts neither B at 768 nor A at 384. A failed rebuild cannot change the active index.

## Exceptions

Text search compares no vectors and can continue independently.
