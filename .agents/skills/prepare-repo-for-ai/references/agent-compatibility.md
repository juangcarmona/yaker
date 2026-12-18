# Agent compatibility reference

Checked on 2026-12-05 against official documentation. This is a dated reference for the named agent surfaces, not a universal discovery algorithm. Use the installed version, configuration, working directory, and native diagnostics to establish behavior for a particular project.

## Portable starting point

The [AGENTS.md format](https://agents.md/) provides project guidance with local scope. Use the exact uppercase filename. A Markdown reference makes material discoverable; it does not guarantee that any agent loads it automatically. Keep reusable skills in their standard folders and add provider-specific files only for a demonstrated need. Do not infer agent support from a shared `.agents/` directory.

## Codex

The [official Codex guide](https://learn.chatgpt.com/docs/agent-configuration/agents-md) documents global guidance followed by a project-root-to-working-directory chain. Per directory, an override file takes priority over `AGENTS.md`, with configured fallback names after those; at most one file is selected there. More local guidance follows broader guidance. The combined document budget defaults to 32 KiB and is configurable. Check overrides, fallback names, the budget, and the actual starting directory before diagnosing a missing rule. Rebuild the instruction chain in a new run after changing the setup.

## Claude Code

The [official memory guide](https://code.claude.com/docs/en/memory#agentsmd) documents direct AGENTS.md support from v2.1.277, with version and session exceptions. Default selection prefers applicable project `CLAUDE.md` or `CLAUDE.local.md`; these can prevent direct AGENTS.md loading. Inspect settings and native memory diagnostics. For a session that needs an adapter, an existing CLAUDE.md can import `@AGENTS.md`; preserve its other rules. A sentence asking Claude to read a file is not an import. Do not require this adapter on every installation or change user settings silently.

## GitHub Copilot

The [GitHub-hosted Copilot guide](https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/add-custom-instructions/add-repository-instructions) distinguishes repository instructions in `.github/copilot-instructions.md`, path-specific `.github/instructions/*.instructions.md`, and agent instructions. Check support for the actual Copilot feature and environment before selecting files. An IDE, cloud agent, and PR reviewer need not consume an identical instruction set. Preserve required path-scoping metadata and avoid duplicating a canonical rule across adapters without an update strategy.

## Verification record

For each intended surface, record agent/version, relevant settings, instruction paths, applicable scope, and how loading was checked. Native file-loading diagnostics are stronger evidence than file existence. A successful response is an observation about that run, not proof of universal compliance. When runtime access would require a paid run or unavailable credentials, keep behavioral verification pending and report the structural checks actually performed.

For agents not covered here, inspect their current official guidance instead of extrapolating these rules. Update this reference's review date when its compatibility claims change; do not treat “December 2026” as evidence about future releases later in the month.
