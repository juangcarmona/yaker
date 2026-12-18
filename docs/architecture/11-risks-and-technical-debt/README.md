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

The first engine in [src/engine](../../../src/engine/) implements the [retrieval service change](../../../openspec/changes/add-retrieval-service/proposal.md). It leaves the following gaps, each a deliberate cut for the trial rather than an oversight:

| Gap | Effect today | When to address it |
| --- | --- | --- |
| No labelled query check before a generation swap | A rebuild switches as soon as every passage has a compatible vector, without checking relevance first. The [runtime view](../06-runtime-view/README.md) asks for that check. | Once the labelled trial corpus exists |
| No rollback to a retired generation | The swap deletes the old vectors in the same transaction. Returning to an earlier profile means a full rebuild. | If rebuild time becomes a problem |
| No approximate nearest-neighbour index | Semantic search scans every vector of the active generation in the scope. | When a measured corpus makes search too slow |
| Text search uses PostgreSQL's `simple` configuration | No stemming, so "returns" does not match "return" in either English or Spanish. | With the Spanish profile and corpus decision |
| No row-level security | Isolation relies on scoped predicates in every query, which the tests cover. | Before a deployment shared by untrusted consumers |
| No metrics endpoint | Operators read structured logs only. | When a deployment needs dashboards or alerts |
| The withdrawal journal never shrinks | It keeps one line per withdrawal forever. | When its size matters, with a compaction tied to backup age |
| Publication fails while the route is marked as changed | The client must retry the publication after the route is verified or the profile is rebuilt. | If clients find the retry burdensome |
| No license | Nobody else may reuse the code yet. | Owner decision |

A mutation check confirmed that the restore test catches a missing journal replay. Removing the fence and lease check from the final publication step did not make any test fail, because a withdrawal deletes the job first and the worker stops at its next lease extension. The fence remains as a second defense; no deterministic test covers the race it guards.

## Interpretations awaiting the owner

The specification left these points open. The engine takes the position shown, and each one can change without reworking the design.

| Point | Position taken |
| --- | --- |
| Retrying a publication after a retryable failure | The identical request returns the same operation, which is queued again rather than duplicated. |
| Embedding routes | One route per deployment. A new profile ID triggers a background rebuild of every scope. |
| Erasure scope | The erasure period also erases superseded and failed revisions, not only withdrawn ones. |
| Backups | YAKER erases what is in its database. Expiring backup copies is the operator's duty. |
| Journal storage | The journal lives outside the database and outside its backups. |
| Journal replay | Replay hides every ready or pending revision older than the recorded withdrawal, so a revision published after it survives. |
| A withdrawal whose commit fails | The journal entry is written before the commit. If the commit then fails, the next start still withdraws the source, even though the caller saw an error. |
| Probe threshold | A cosine similarity below 0.99 on the fixed probe marks the route as changed. |

The unresolved product and deployment choices are the token issuer, endpoint and profile guarantees, the Spanish profile and corpus, cross-language search, performance targets, storage capacity and the restore procedure.
