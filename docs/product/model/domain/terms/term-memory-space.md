---
id: TERM-MEMORY-SPACE
type: domain-term
title: Memory space
status: draft
defined-in: BC-RETRIEVAL
uses-terms: [TERM-SCOPE]
---

## Definition

An explicitly managed namespace for versioned memory entries within one consumer and domain. Its identity includes a stable space identifier. It has an accountable owner, a purpose, named grants, lifecycle state and a retention policy. The purposes are agent, instance, session, handoff, decisions and results. A space can be private or explicitly shared within its consumer.

## Identity and access

An agent identity survives model changes. An instance identifies one execution; a restart creates a new instance unless the calling system explicitly resumes the same execution. A session identifies an interaction or task and may involve several instances. These associations are metadata verified against trusted caller context, not grants. Parentage never implies access, and credentials are not stored as memory.

## Lifecycle

An open space accepts authorized writes. Closing makes it read-only and does not erase it or expand its readers. Archiving excludes it from ordinary recall while separately permitted historical reads remain possible. Withdrawal, expiry and erasure follow BR-MEMORY-LIFECYCLE. Closing a session or instance does not implicitly copy its entries into agent memory or another space.

## Legacy boundary

An existing domain is not automatically exposed as shared memory. Legacy requests keep their existing document namespace. New space grants must be explicit, bounded by the consumer and domain, and checked on every operation.

## Distinguish From

A process, model, credential or document name. A space is a persistent managed boundary whose purpose and membership can outlive any of them.

## Usage

Agent A can read its agent memory and an explicitly shared decision space while its sibling instance's private session remains inaccessible.
