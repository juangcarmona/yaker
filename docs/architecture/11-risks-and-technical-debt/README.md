---
title: Risks and technical debt
arc42-section: "11"
description: Known risks, technical debt, and their planned responses.
---

# 11. Risks and technical debt

## Risks

| Risk | Consequence | Decision or evidence needed |
| --- | --- | --- |
| A consumer needs permissions below the domain level. | A correct domain filter could still disclose restricted text. | The owner accepted domain-wide reads for the trial. Put a mixed readership in separate domains. |
| A route silently changes model revision or retains input. | Equal-length vectors may become meaningless, or text may leave an approved boundary. | Require deployment controls, known-input checks and a retention agreement. A probe alone cannot prove model identity. |
| A restore or late job reintroduces a withdrawn source. | Readers see revoked instructions. | Test restore reconciliation and generation fencing. |
| No erasure period is configured. | Withdrawn text and vectors stay stored indefinitely, which raises storage and the impact of a leak. | Log the missing period at startup and state it in operator documentation. |
| Rebuilding doubles storage or starves searches. | Corrections stall or requests time out. | Measure peak space and query latency under load before selecting topology and limits. |
| The trial overfits one corpus. | A high score on the PDaC.dev and ProductShape documentation may not transfer to another consumer or to Spanish. | Collect independent labels, test another client and run a Spanish set before generalizing the result. |

## Technical debt

There is no deployed engine to assess. The unresolved choices are the token issuer, endpoint and profile guarantees, the Spanish profile and corpus, performance targets, storage capacity and the restore procedure. The [decision records](../09-architecture-decisions/README.md) describe proposals rather than commitments.
