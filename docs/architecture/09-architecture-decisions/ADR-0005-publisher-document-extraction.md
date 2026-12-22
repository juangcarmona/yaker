---
id: ADR-0005
title: Keep document extraction with the source application
status: Proposed
date: "2026-12-22"
deciders: [juangcarmona]
---

<!-- markdownlint-disable-next-line MD025 -->
# ADR-0005: Keep document extraction with the source application

## Context

A school menu had text on one of 15 pages. The text layer on that page listed several date headers together, so reading order alone lost their table associations. Yaker could index that text, but its operation could certify only the submitted revision.

## Decision

Have DomusMind extract under a versioned profile. Use positioned text first and consider bounded, local OCR for raster pages or missing regions. Resolve dates and diets from the table geometry before publishing searchable cell text. Keep page coverage, original file revision and source-line mapping in DomusMind. Yaker retains the existing text, revision, line span and opaque reference contract. Herd receives evidence IDs and excerpts only after DomusMind authorizes the audience and validates the citations.

## Alternatives considered

- Keep content-order text only. It is cheap and usable for linear documents. This menu loses 14 pages and gives weak date-to-dish evidence even on the remaining page.
- Parse originals in Yaker. This duplicates custody, introduces a PDF and OCR runtime in a retrieval service, and leaves original access decisions upstream anyway.
- Use remote OCR or a vision model. The first experiment can run on local CPU with bounded work and explicit uncertainty. Remote processing would require a separate approval and data policy.

## Consequences

- A partial index can support one verified claim and report gaps elsewhere. Exact page and revision remain available for citation checks.
- Rendering and layout validation add CPU and failure cases to the existing document worker. Qualify resource ceilings and abstention on synthetic scans before enabling the profile.
- Profile upgrades require a fresh exact publication and a matching new page map. Permanent retirement continues to fence the same source identity, including on restore.

## References

- [Draft Product Change](../../product/changes/active/chg-document-ocr-evidence/change.md)
- [Document ingestion contract](../../integrations/document-ingestion-contract.md)
- [Retrieval boundary](ADR-0001-retrieval-boundary.md)
- [Embedding profiles](ADR-0002-embedding-profiles.md)
- [Authorized revision search](ADR-0003-filter-authorized-revisions-before-ranking.md)
- [Permanent source retirement](ADR-0004-permanent-source-retirement.md)
