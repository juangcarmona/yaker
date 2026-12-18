---
id: UC-PUBLISH
type: use-case
title: Publish or replace a source
status: draft
primary-actor: ACT-PUBLISHER
bounded-context: BC-RETRIEVAL
governed-by: [BR-ISOLATION, BR-CURRENT-SOURCE, BR-COMPATIBLE-VECTORS]
uses-terms: [TERM-SCOPE, TERM-EMBEDDING-PROFILE]
---

## Goal

Make a complete, identifiable revision searchable without exposing a partly processed document.

## Trigger

The source owner adds or corrects a document.

## Preconditions

The publisher has write permission in the target scope and knows the current revision for a replacement.

## Main Flow

1. Submit a nonempty UTF-8 plain text or Markdown document within the operator's size limit for its format (1 MiB by default), with source key, revision and reference. Markdown is text; linked content is not fetched.
2. Receive an operation reference. Check whether it is pending, ready or failed, and which revision is visible.
3. On readiness, readers can find the new revision by text and meaning.

## Alternative Flows

An identical retry returns the existing operation. A replacement names the expected current revision. One publication per source may be pending at a time.

## Failure Conditions

Reject invalid text, unsupported formats, excess size, stale preconditions and reuse of a revision for different input. A processing failure reports a reason and whether retry is possible. It never publishes partial content.

## Postconditions

The new revision replaces the old one in both search modes together.
