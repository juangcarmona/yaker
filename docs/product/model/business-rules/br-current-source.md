---
id: BR-CURRENT-SOURCE
type: business-rule
title: Expose complete current content and explicitly selected history
status: draft
applies-to: [BC-RETRIEVAL]
uses-terms: [TERM-SCOPE, TERM-MEMORY-ENTRY]
---

## Rule

For a legacy source, only its current ready revision may appear in search. Pending or failed replacements leave the previous revision searchable. Legacy behavior is unchanged.

For memory notes and handoffs, ordinary recall exposes the eligible ready current revision. For decisions and results, ordinary recall exposes only the eligible accepted revision. A ready proposal cannot displace an accepted revision without a separately authorized validity transition. A candidate replacement is visible only through explicitly permitted proposal/history operations until acceptance.

Complete memory reads identify one exact content revision and its current lifecycle metadata version. Historical/draft reading is explicit and separately authorized; it never makes noncurrent content eligible for ordinary recall. Publication readiness is consistent across direct reads and both search modes: an operation reports pending, ready or failed rather than serving a partial entry.

Withdrawal, expiry and current authorization take precedence over publication, indexing, cached results and older revision references. Late work and restored backups cannot revive inaccessible content. Both content and lifecycle preconditions fence concurrent changes.

## Rationale

Mixing revisions or silently treating an edited proposal as accepted knowledge can change a decision without approval.

## Examples

A failed handoff correction leaves its earlier eligible revision available with its original receipts. A pending decision proposal leaves the current accepted decision in ordinary recall. An archived accepted result stays out of ordinary recall even when its text still exists. Directly reading an old revision does not bypass withdrawal.

## Exceptions

A previously delivered reference identifies its original revision; it does not promise indefinite retention or continued authorization.
