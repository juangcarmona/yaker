# Propose JavaScript and TypeScript controls

Read this profile for browser and Node.js components. Inspect the package manager, runtime, workspaces, lockfile, existing rules, and CI commands. Preserve the chosen package manager and existing adequate controls.

## Source analysis and behavior

Choose security-specific rules with framework and data-flow coverage appropriate to the risk. Type checking and ordinary linting do not establish injection or authorization coverage. Inspect wrappers and custom frameworks before relying on modeled sources, sanitizers, and sinks.

Semgrep CE documents analysis within a function; commercial Semgrep Code offers deeper analysis. CodeQL supports JavaScript/TypeScript, but custom frameworks may need modeling. Verify actual edition, rules, licensing, and execution location. Prefer pinned local rules or an identified ruleset when reproducibility matters. Check rule licensing separately before redistributing rules.

For SAST, test a representative unsafe path and its safe counterpart. Use the selected CLI's documented error and policy-failure behavior; a successful scan that only prints findings may not block anything. Inspect ignored paths, changed-file scans, workspace coverage, and parser failures.

For object authorization, propose behavior tests with distinct users and tenants. For XSS, test the actual rendering context and legitimate escaped content. A regex for dangerous API names cannot establish either security contract.

## Dependencies and secrets

Use the repository's resolved dependency graph and package-manager audit, or a compatible scanner. For npm, `npm audit --audit-level=high` is an example of a proposed high/critical failure threshold, not a universal policy. npm documents that this changes failure behavior without filtering the report. Verify the installed npm version and relevant workspace/dependency scope.

Handle unavailable registries or advisory data as incomplete analysis under the chosen policy. A lockfile-consistent install is not an audit. Do not propose automatic `audit fix --force` as an unattended security gate: dependency remediation needs compatibility verification.

For secret detection, choose whether current files, the proposed diff, or Git history must be examined. Ensure reports redact matched values. Secret revocation is a separate response action; deleting a committed value does not revoke it. Include build-time tooling when it can access publishing credentials or alter delivered assets.

## Validation and integration

Show the chosen rule or test rejects the violating sample and accepts the corrected version. Check relevant workspace exclusions and analysis failures. Keep credential-bearing jobs separate from untrusted PR execution. Read [CI enforcement](../mechanisms/ci-enforcement.md) when blocking integration or deployment is part of the proposal.

## Primary references

Reviewed on 2026-12-05. Use targeted lookup for the selected tool and version.

- [npm audit threshold and exit behavior](https://docs.npmjs.com/cli/v11/commands/npm-audit/).
- [Semgrep analysis scope](https://docs.semgrep.dev/semgrep-code/semgrep-pro-engine-intro).
- [CodeQL languages and framework models](https://docs.github.com/en/code-security/concepts/code-scanning/codeql/codeql-code-scanning).
