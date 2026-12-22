---
id: BC-RETRIEVAL
type: bounded-context
title: Authorized evidence and memory retrieval
status: draft
---

## Responsibility

Make authorized current evidence searchable and traceable, and hold explicitly published memory with direct reads and controlled lifecycle transitions. A reader must distinguish complete stored memory from ranked search excerpts and current knowledge from retained history.

## Language

A source has a stable key and immutable content revisions. A passage is a contiguous excerpt of one revision. A memory space bounds entries, grants and retention within a consumer/domain. A handoff fixes exact required revisions. Decisions and results carry explicit acceptance and validity independently of readiness and archival visibility.

## Boundaries

For legacy documents, the publisher maintains a searchable copy of an externally owned original. For memory entries, YAKER retains the authoritative explicitly published text and metadata; external references remain supporting evidence. The owner controls what is published, shared, accepted and retired. Applications control prompts, interpretation and subsequent execution.

## External Relationships

Publishers provide content and provenance. Stewards manage spaces and exercise explicit lifecycle authority. Readers retrieve complete entries or search permitted excerpts. The operator configures embeddings and declares backup retention. YAKER neither orchestrates agents nor captures conversations automatically.
