---
title: Risks and technical debt
arc42-section: "11"
description: Known risks, technical debt, and their planned responses.
---

# 11. Risks and technical debt

## Risks

| Risk | Consequence | Decision or evidence needed |
| --- | --- | --- |
| A consumer needs permissions below the domain level. | A correct domain filter could still disclose restricted text. | Owner must confirm a homogeneous readership or exclude that collection. |
| A route silently changes model revision or retains input. | Equal-length vectors may become meaningless, or text may leave an approved boundary. | Require deployment controls, known-input checks and a retention agreement. A probe alone cannot prove model identity. |
| A restore or late job reintroduces a withdrawn source. | Readers see revoked instructions. | Test restore reconciliation and generation fencing. Agree on erasure and backup expiry separately. |
| Rebuilding doubles storage or starves searches. | Corrections stall or requests time out. | Measure peak space and query latency under load before selecting topology and limits. |
| The trial overfits one handbook. | A high score may not transfer to a second consumer. | Collect independent labels and test another client before generalizing the result. |

## Technical debt

There is no deployed engine to assess. The unresolved choices are the issuer and grant source, endpoint and profile guarantees, supported corpus and languages, performance targets, storage capacity and restore policy. The [decision records](../09-architecture-decisions/README.md) describe proposals rather than commitments.
