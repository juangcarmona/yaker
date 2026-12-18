---
id: QR-RETRIEVAL
type: quality-requirement
title: Find useful evidence within five results
status: draft
quality-attribute: relevance
applies-to: [JRN-FIND-EVIDENCE, UC-SEARCH]
verification:
  - id: EXACT
    scenario: Text search finds a labelled passage in the top five for at least 9 of 10 identifier questions.
  - id: MEANING
    scenario: Semantic search finds a labelled passage in the top five for at least 8 of 10 paraphrases and beats text search on that set.
  - id: TRACE
    scenario: Every returned passage matches the cited lines of a permitted current revision.
---

## Requirement

Readers must be able to verify a useful passage without scanning more than five results. These trial thresholds need owner approval.

## Measurement

Freeze a representative handbook snapshot and 20 answerable questions before tuning. Have the source owner label acceptable revisions and line ranges. Include similar procedures with different identifiers and wording. Run both modes on every question with the same grants, snapshot and result count. Record the profile, dimensions and corpus version.

Count a hit once per question when any of the first five passages contains a labelled range in the right revision. Count failures as misses. Report hits by mode and group, plus the share of all excerpts that match their source exactly. Require 100% traceability and zero unauthorized or withdrawn passages. If semantic search adds no hits on paraphrases, reconsider its cost rather than claiming a benefit. This small set tests the hypothesis, not general performance.
