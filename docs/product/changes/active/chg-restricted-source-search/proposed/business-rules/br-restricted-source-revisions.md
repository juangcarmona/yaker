---
id: BR-RESTRICTED-SOURCE-REVISIONS
type: business-rule
title: Constrain restricted search before ranking
status: active
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-SCOPE]
---

## Rule

A restricted collection requires explicit scope from a reader that the operator authorizes to assert current source-revision permissions for that collection. Only the intersection of exact requested versions, the active revisions and the authenticated consumer and domain is eligible to influence candidates, ranking, excerpts or counts. A missing, malformed or oversized scope is rejected. An explicit empty scope yields no results. An unsupported request cannot broaden the collection. Source keys or revisions outside the caller's authority reveal no existence information.

## Rationale

Permissions must bound what retrieval processes and reveals, including indirect leakage through ranking.

## Examples

If revision A becomes inactive after the caller calculates its scope, revision B of that source cannot appear until the caller explicitly includes B. A higher-ranked restricted source outside the requested set cannot displace an authorized result.

## Exceptions

Uniform collections follow their existing collection-wide grants.
