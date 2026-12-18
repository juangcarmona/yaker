---
id: BC-RETRIEVAL
type: bounded-context
title: Private collection retrieval
status: draft
---

## Responsibility

Make the current, permitted passages of a collection searchable and traceable to their source.

## Language

A source has a stable key and distinct revisions. A passage is a contiguous excerpt of one revision, identified by its location in that text.

## Boundaries

The source owner controls the original document. How a reader interprets an excerpt lies outside retrieval.

## External Relationships

Publishers provide content and references. Search consumers resolve those references. An operator configures how YAKER obtains comparable embeddings.
