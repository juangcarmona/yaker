---
id: JRN-FIND-EVIDENCE
type: journey
title: Verify a returns procedure against the current handbook
status: draft
primary-actor: ACT-READER
steps:
  - use-case: UC-PUBLISH
  - use-case: UC-SEARCH
  - use-case: UC-WITHDRAW
---

## Intended Outcome

A support agent can check the applicable rule in the original handbook rather than rely on a generated answer.

## Entry Conditions

The publishing and search applications have separate write and read grants for the same consumer's `support` domain. They agree on how to open a reference to a particular handbook revision.

## Journey Narrative

1. The publisher submits `returns.md`, revision `r1`. Its second line reads: "RMA-17: Return unopened items within 30 days." The publisher waits for the revision to become ready.
2. A reader searches for `RMA-17` in text mode and asks "How long can I send a sealed purchase back?" in semantic mode. In this example both return that line among the first five passages.
3. The application opens the supplied reference at `r1`, line 2. The support agent checks the wording before advising the customer.
4. The publisher corrects the period to 14 days in `r2`. Once ready, only `r2` can appear. After withdrawal, neither lookup can return either revision.

## Variants and Branches

If the correction fails, the publisher sees a failure and readers still see `r1`. A reader in another domain cannot inspect either the operation or the passage. A semantic outage leaves an explicit text search available.

## Completion Conditions

Every displayed excerpt can be checked against the cited revision at the time of the search. Withdrawal removes it from subsequent results even if an older publication finishes late.
