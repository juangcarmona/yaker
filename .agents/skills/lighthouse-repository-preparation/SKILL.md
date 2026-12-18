---
name: lighthouse-repository-preparation
description: Prepare or reconcile agent guidance in a Lighthouse repository using its selected profiles and canonical product and architecture authorities.
---

# Prepare a Lighthouse repository for agents

Use this composition during initialization, existing-project adoption, or instruction reconciliation. Read the packaged `prepare-repo-for-ai` skill and its conditional references. In an adopter it is at `.agents/skills/prepare-repo-for-ai/SKILL.md`; in this package it is the sibling `../prepare-repo-for-ai/SKILL.md`.

1. Inspect the actual repository, `lighthouse.json`, selected profiles, package versions, current instructions and agent surfaces. Preserve unrelated work and existing authorization.
2. Use Lighthouse's `src/`, `docs/`, `infra/` and `scripts/` boundaries and recorded exceptions. Keep root instructions concise and link conditional guidance from its owning scope.
3. Read `.product/config.yaml` to locate the configured product root, normally `docs/product/`. Direct product work to its model, Product Changes and installed ProductShape capabilities. Keep provider-owned templates, citations and integrations managed through their CLI.
4. Inspect the adopted ArcShape configuration and existing architecture layout, normally `docs/architecture/`. Link architecture evidence and ADRs where the project owns them. Preserve the canonical collection instead of creating another tree.
5. Add selected stack and visual guidance. For the visual profile use the projected `docs/design/DESIGN.md`. Verify setup and check commands against actual manifests and CI.
6. Connect the existing commands to the required skills and their output contracts. A command may compose several skills; a skill does not need its own command. Use `.lighthouse/commands.json` and the selected SDLC package as the command authority.
7. Prepare scoped AGENTS.md changes and minimal adapters for the hosts actually in use. Reconcile managed assets through Lighthouse or their owning provider. Do not overwrite an existing AGENTS.md or initialize provider content as an incidental instruction edit.
8. Check links, scope, conflicting instructions, required resources and available host discovery diagnostics. Report the prepared files, checked commands and material gaps. Files existing on disk do not prove native activation.

Apply only the operations covered by the user's request. Initialization, product decisions, architecture acceptance and remote publication retain their existing authorities. Completion means the repository guidance reaches its actual product, architecture, profile and skill sources, with unresolved preparation gaps explicit.
