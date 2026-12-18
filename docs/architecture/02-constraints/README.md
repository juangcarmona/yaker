---
title: Architecture constraints
arc42-section: "02"
description: Technical, organizational, and convention constraints that shape the architecture.
---

# 2. Architecture constraints

## Technical constraints

[Issue #1](https://github.com/juangcarmona/yaker/issues/1) sets Rust as the implementation direction and an OpenAI-compatible embeddings API as the initial external contract. [CON-INDEPENDENCE](../../product/changes/active/chg-initial/proposed/requirements/constraints/con-independence.md) rules out dependencies on Sentra, consumer databases and a mandatory embedding gateway. Axum, Tokio, SQLx and PostgreSQL with pgvector are candidates.

## Organizational constraints

The owner must approve the consumer trial, domain-wide read policy, data destinations and retention before real documents enter the service. No endpoint, operating budget, latency objective or hosting platform is agreed. Product acceptance is separate from approval of the proposed architecture.

## Conventions

Lighthouse covers repository checks and the visual contract. Its current catalog has no Rust profile, Cargo scaffolding or checks for compilation, formatting, Clippy, Rust tests or database migrations. The manifest describes the planned service and presentation surfaces together as `full-stack`; the MCVP remains API-only. Node packages support documentation and design, not the engine.
