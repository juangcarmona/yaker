---
id: CHG-DOCUMENT-OCR-EVIDENCE
type: product-change
title: 'Preserve evidence from locally extracted documents'
status: draft
base-revision: '93bd87e6d7805e8119e285f6fc4e993917b577d8'
operations:
  add:
    - FR-EXTRACTED-SOURCE-EVIDENCE
  modify: []
  remove: []
---

## Problem

The source application can publish text for one page of a scanned document. A ready operation then confirms that text was indexed, even when other pages and table relationships are missing. The application cannot infer what the full document says from an empty search.

## Intended Product Outcome

A publisher can supply locally extracted text and resolve exact-revision citations to the original. The consuming application can distinguish an active partial index, processing or failure, and an answer that lacks evidence. A calendar answer ties each dish to the right date and diet.

## Rationale

A real 15-page school menu had extractable text on one page. Even that page's reading order placed multiple date headers before their respective dish columns. A publisher-side OCR and layout profile can address both gaps while keeping file custody and audience decisions with the source application.

## Affected Product Areas

Source publication, index status and verifiable retrieval in Yaker. DomusMind owns the proposed OCR and extraction profile, original files, coverage and household authorization. Herd consumes current cited evidence.

## Open Questions

DomusMind must approve the extraction and coverage contract, qualify a locally provisioned renderer and OCR profile, and agree how uncertain cells and resource limits appear to readers. Validate date and diet attachment on labeled synthetic scans before offering OCR-derived answers.

## Product Acceptance

- A mixed PDF can report page-level coverage and cite an accessible page for a verified statement. Missing pages or ambiguous table cells cannot establish an absent fact, an alternative diet or actual consumption.
- Bounded local processing can stop with an explicit incomplete or failed result. External OCR and model calls are unnecessary for this proposal.
- An updated extraction uses a fresh publication revision. A stale hit or restored permanent retirement cannot supply evidence for a new answer.

## Out of Scope

PDF upload or OCR inside Yaker, access grants, rating changes to retrieval, an automatic document migration, and deployment.
