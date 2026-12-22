---
id: TERM-HANDOFF
type: domain-term
title: Handoff
status: draft
defined-in: BC-RETRIEVAL
uses-terms: [TERM-MEMORY-SPACE, TERM-MEMORY-ENTRY]
---

## Definition

A bounded, versioned transfer of work context in a handoff space, addressed to named recipients. It includes the objective, current state, completed work, pending work, blockers, relevant decisions/evidence and a manifest of exact required entry revisions. Explicit empty sections distinguish nothing pending from information omitted.

## Lifecycle

Draft content can change. Sealing fixes a ready handoff revision and its manifest. Each intended recipient can record receipt of that exact revision. A correction produces a new revision requiring its own seal and receipts. Receipt is acknowledgement of a complete transfer, not approval of decisions, acceptance of results or authorization to perform the pending work.

## Boundaries

The manifest can include bounded copies explicitly published into the handoff space or references the recipients are explicitly allowed to read. A copy retains provenance but has its own lifecycle. A reference does not silently follow the latest source revision. Missing, withdrawn, expired or inaccessible required content makes the handoff incomplete and blocks new receipts.

## Distinguish From

An ordinary note, a summary with unverified links or an instruction to execute pending work. A handoff has an explicit completeness contract and recipient-bound receipts.

## Usage

A replacement session opens H1 revision r3, retrieves its required manifest and acknowledges r3. A later r4 requires a new receipt.
