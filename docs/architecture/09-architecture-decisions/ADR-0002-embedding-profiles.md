# Bind embeddings to an immutable index profile

Status: Proposed, 2026-12-18. Traces to [BR-COMPATIBLE-VECTORS](../../product/changes/active/chg-initial/proposed/business-rules/br-compatible-vectors.md) and [CON-INDEPENDENCE](../../product/changes/active/chg-initial/proposed/requirements/constraints/con-independence.md).

## Context

Providers can expose different models behind the same route. A dimension check catches a short vector but cannot distinguish two unrelated models with identical output lengths.

## Proposal

Keep a configurable [OpenAI-compatible boundary](../08-crosscutting-concepts/README.md) and bind each index generation to a versioned profile and dimensions. Use that same profile for document and query encoding. Refuse unknown or incompatible results and [build a replacement generation](../06-runtime-view/README.md) before changing the active binding.

## Alternatives and consequences

An embedded model would avoid sending text outside the process but add model distribution and runtime dependencies. A required gateway would couple deployments to an intermediary. Switching in place by alias or length alone could silently corrupt retrieval. Separate generations need temporary storage and access to source text, but preserve a known-good index during a failed migration. Approval depends on the endpoint's revision guarantees, data policy and rebuild budget.
