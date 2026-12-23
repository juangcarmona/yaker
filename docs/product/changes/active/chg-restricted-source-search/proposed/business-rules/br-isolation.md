---
id: BR-ISOLATION
type: business-rule
title: Authorize each operation in one collection
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-SCOPE]
---

## Rule

YAKER must derive the consumer from authenticated identity and check the domain and action before processing any request. Read permits search. Write permits publication, operation status and withdrawal. Deny everything else without revealing source existence, counts or excerpts.

The operator configures which consumer may read or write each domain and which reader may assert source scope for a restricted collection. A publisher decides what to submit, not who may read it.

## Rationale

Guessing a source key or operation reference must not reveal another collection's contents.

## Examples

A write-only publisher cannot search. A reader in `support` cannot inspect `finance`. Another consumer's `support` results cannot affect ranking, even for an identical query.

## Exceptions

Uniform collections require every reader within a domain to be entitled to every source in that domain. Restricted collections enforce BR-RESTRICTED-SOURCE-REVISIONS in addition to this rule.
