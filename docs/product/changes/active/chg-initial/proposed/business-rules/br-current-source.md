---
id: BR-CURRENT-SOURCE
type: business-rule
title: Show only the latest complete publication
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-SCOPE]
---

## Rule

For each source in a scope, only the current ready revision may appear in searches. Withdrawal takes precedence over pending work.

## Rationale

Mixing excerpts from different revisions can present a policy that never existed.

## Examples

A pending or failed replacement leaves the previous revision searchable. A late result from a withdrawn publication cannot restore the source. Neither can restoring a backup taken before the withdrawal.

## Exceptions

None. A reference already delivered identifies the original revision; it is not a promise that the source owner will retain it forever.
