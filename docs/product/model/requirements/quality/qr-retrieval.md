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

Readers must be able to verify a useful passage without scanning more than five results. The owner approved these trial thresholds on 18 December 2026.

## Measurement

Freeze an English snapshot of the PDaC.dev and ProductShape documentation and 20 answerable questions before tuning. The owner labels acceptable revisions and line ranges. Include similar passages with different identifiers and wording. Run both modes on every question with the same grants, snapshot and result count. Record the profile, dimensions and corpus version.

Count a hit once per question when any of the first five passages contains a labelled range in the right revision. Count failures as misses. Report hits by mode and group, plus the share of all excerpts that match their source exactly. Require 100% traceability and zero unauthorized or withdrawn passages. If semantic search adds no hits on paraphrases, reconsider its cost rather than claiming a benefit. This small set tests the hypothesis, not general performance.

The target languages are English and Spanish. An English trial says nothing about Spanish, which needs its own labelled questions and may need a different embedding profile. Whether a Spanish query should find an English passage is an open question in the change.
