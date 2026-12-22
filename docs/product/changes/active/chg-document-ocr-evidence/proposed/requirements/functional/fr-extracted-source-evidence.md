---
id: FR-EXTRACTED-SOURCE-EVIDENCE
type: functional-requirement
title: Keep publisher-extracted evidence traceable
status: draft
derived-from: [UC-PUBLISH, UC-SEARCH, CON-INDEPENDENCE]
verification:
  - id: ACTIVE-PARTIAL
    scenario: A publisher indexes only some original pages and resolves the returned exact-revision line ranges to those pages while retaining its separate coverage record.
  - id: FAILED-PUBLICATION
    scenario: A provider rejects a publication and the publisher can distinguish the failed operation from an active revision that returned no evidence.
---

## Requirement

Yaker must report whether the exact submitted text revision became active and return an exact revision and line span for its passages. The publisher can associate that revision with an extraction profile, coverage record and original page map.

## Rationale

The source application holds the original, can determine how much of it was extracted, and can authorize each citation. Index readiness describes submitted text and does not establish original coverage.
