---
title: Introduction and goals
arc42-section: "01"
description: System purpose, stakeholders, and architecture goals.
---

# 1. Introduction and goals

## Requirements overview

The [handbook journey](../../product/changes/active/chg-initial/proposed/journeys/jrn-find-evidence.md) asks a narrow question: can two independent clients find the right passage, check its source and stop seeing it after withdrawal? A client looking up `RMA-17` should not have to run a language model or know how another application builds a prompt.

## Quality goals

Protect collection boundaries before ranking. Make a correction visible all at once. Keep every excerpt verifiable, even after splitting a document for search. Measure the extra value of semantic search against text search on the same questions. The [quality scenarios](../10-quality-requirements/README.md) describe what would count as evidence.

## Stakeholders

The source owner controls what may leave the collection. The [publisher](../../product/changes/active/chg-initial/proposed/actors/act-publisher.md) needs a reliable publication outcome. The [reader](../../product/changes/active/chg-initial/proposed/actors/act-reader.md) needs a stable contract. Operators need to diagnose failures and replace an embedding service without corrupting an index. The product owner decides whether the resulting evidence justifies the scope.
