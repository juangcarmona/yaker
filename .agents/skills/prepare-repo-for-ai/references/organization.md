# Scope instructions around real work

Use this guide to organize a monorepo or revise contradictory and overloaded guidance. Examples illustrate decisions, not a mandatory repository layout.

## Separate always-needed guidance from conditional detail

A root `AGENTS.md` can name the project's purpose, important boundaries, verified setup/check entrypoints, and the conditions for reading specialized documents. Link the actual contribution, product, and architecture sources rather than restating them. Explain a constraint whose reason is not visible in configuration. A generic tutorial on SOLID seldom needs to load on every task.

For a monorepo with a web client and a worker, the root carries shared expectations. A web instruction file can add UI verification and accessibility guidance; a worker instruction file can add queue semantics and its targeted tests. Create those files only when their paths have meaningful local requirements. Keep common restrictions at the shared scope and use runtime-specific precedence to determine what is effective.

A small repository may need one file and existing scripts. Do not add a routing directory, framework, or provider file just to resemble a larger project.

## Example: conflicting test commands

The root guide says to run `npm test`; a worker guide names `make test-worker`. Inspect manifests and Make targets to establish which commands exist and what each covers. If the root command is an aggregate, explain when the worker command is sufficient and when the aggregate is required. If a command is stale, correct the source that owns it and update affected references.

Do not invent `npm run verify` because it is a useful conventional name. If a canonical script needs adding, make that a scoped implementation decision and verify it. Report unavailable services as unverified coverage rather than a passing test.

## Preserve authority and managed assets

When product intent is owned by ProductShape, route agents to its configured model and installed workflow. Architecture remains in the existing ArcShape layout when present. A newly generated root `PRODUCT.md` or architecture tree must not compete with those sources.

Provider-generated integration files have owners and integrity metadata. Use their generation or update mechanism for intended changes. Do not overwrite them with copied instructions. Preserve hand-authored exceptions and inspect conflicts before removing an adapter.

## Validate useful behavior

Inventory file scope, relative links, live commands, and contradictions. Compare effective guidance for representative root and nested tasks. If runtime verification is unavailable, state that the layout was inspected but loading was not observed. Recheck after changing agent versions or configuration.

Write one logical Markdown prose paragraph per source line when the target uses that convention. Paragraph boundaries and list structure remain meaningful; disabling a line-length rule alone does not configure instruction scope.
