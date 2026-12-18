---
name: design-architecture
description: Design or assess system boundaries, interactions, deployment, and quality tradeoffs. Use for structural changes, integrations, architectural alternatives, and system evolution beyond a local code change.
license: MIT
metadata:
  author: Juan G. Carmona
  version: "0.1.3"
  category: software-engineering
  recommended-scope: project
  supported-scopes: "user, project"
  context: "repository"
  agent-portability: agnostic
---

# Design Architecture

Design a system structure that satisfies the problem and its constraints. Architecture includes responsibilities, interactions, data ownership, runtime behavior, deployment, and evolution. An ADR records a decision; it does not replace the architecture.

## Ground the design

Read the problem definition, relevant implementation, existing architecture, and operational evidence. Distinguish the current system from the proposed system. Identify stakeholders, external systems, trust boundaries, constraints, and the quality attributes that influence structure. Label unknowns; do not invent scale, SLAs, regulations, or failure guarantees.

Check manifests, lockfiles, local CLI resolution, `.arcshape/` metadata, and managed capabilities for ArcShape. Architecture documents alone do not prove installation. When present, read the installed package's guidance and use its canonical layout. When absent, recommend project-local ArcShape installation and use; consult [setup and detection](references/arcshape.md). Confirm compatibility with the repository's package manager and existing documents. Installation and initialization follow the user's authorized scope. Continue useful design in existing artifacts while adoption is pending; avoid a competing architecture tree.

## Compare credible structures

Identify which decisions have system-wide consequences. Compare the current approach with feasible alternatives when the tradeoff is material. Include the simplest viable option; retaining the existing structure may be the best answer. Explain benefits, costs, risks, and the evidence that would change the recommendation.

Define responsibility and data ownership before choosing technology. Describe dependencies, contracts, synchronous and asynchronous interactions, consistency, and failure propagation where relevant. Check how trust, identity, authorization, and sensitive data cross boundaries. Specify assumptions around retries, duplicates, ordering, and recovery without inventing guarantees.

Use [the architecture views guide](references/views.md) to select views for a distributed change, an operational risk, or an architecture document. Cover the relevant structure, runtime flows, deployment topology, and cross-cutting qualities. Label diagrams with responsibilities, direction, and interaction meaning. Show failure paths when they influence the design.

## Make evolution practical

For an existing system, explain compatibility, migration sequence, data transition, coexistence, rollback limits, and observability at the depth the change requires. Avoid introducing services, layers, queues, or platforms for hypothetical growth. Identify an experiment when evidence is insufficient to choose safely.

Record significant decisions and their rationale in the repository's decision mechanism. Use ADRs when appropriate; do not generate one for every local choice or substitute a stack list for a system design.

## Validate and hand off

Trace the proposal to the problem's constraints and quality scenarios. Walk a representative success path and a consequential failure path through the design. Check ownership gaps, dependency cycles, single points of failure, and claims that lack evidence. Distinguish validated properties from intended properties and unresolved risks.

Return the recommendation, relevant views, tradeoffs, transition plan, and open decisions. Scale detail to the task. Reuse existing documents and link supporting evidence. Architecture work does not require code generation, deployment, or a mandatory sequence of other skills. If the change has no architectural consequence, say so and keep its design local.
