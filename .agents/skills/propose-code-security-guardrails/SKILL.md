---
name: propose-code-security-guardrails
description: Propose stack-appropriate, verifiable security controls for source code and its delivery pipeline. Use to close analysis gaps or prevent recurrence with build checks, tests, CI gates, or deployment evidence; a proposal does not claim installed enforcement.
license: MIT
metadata:
  author: Juan G. Carmona
  version: "0.1.2"
  category: security
  recommended-scope: project
  supported-scopes: "user, project"
  context: repository
  agent-portability: agnostic
---

# Propose Code Security Guardrails

Turn relevant code risks and coverage gaps into concrete, verifiable control proposals. Work from the repository and existing mechanisms; a prior review report or another skill is optional.

## Inspect the current controls

Identify the stack, trust boundaries, build and test commands, security tools, CI triggers, and delivery protections. Verify report freshness and revision when evidence is available. Treat unavailable settings as unknown. Validate supplied findings against current code before using them to justify a control.

Separate exploitable defects, missing coverage, and existing effective controls. Prefer configuring an adequate installed mechanism over adding another scanner. Check language and framework coverage, licensing, runtime cost, maintenance, and code/data transfer before recommending a service.

## Load only applicable references

- For each proposed control, use [the control contract](references/control-contract.md) to define evidence and acceptance.
- For .NET build, audit, or endpoint controls, read [the .NET profile](references/stacks/dotnet.md).
- For JavaScript/TypeScript source, package, or endpoint controls, read [the JavaScript/TypeScript profile](references/stacks/javascript-typescript.md).
- When a proposal must block CI, merges, or deployment, read [the enforcement guide](references/mechanisms/ci-enforcement.md).

For other stacks, inspect authoritative tool documentation and declare the missing bundled profile. For mixed stacks, load only profiles whose components need controls. Keep the essential proposal understandable without requiring another skill.

## Design a proportionate proposal

For a substantiated existing defect, state the immediate source correction separately from recurrence prevention; a new scanner does not repair vulnerable behavior. Map each priority risk to a specific rule, configuration, or test and the point where it runs. Test the affected behavior across the trust boundary as well as the checker: demonstrate the vulnerable variant fails and the corrected variant preserves legitimate uses. Select static analysis, dependency/secret checks, negative authorization tests, or other mechanisms according to the risk. Separate prevention, detection, and mandatory enforcement. Deterministic execution does not imply complete vulnerability detection; fuzzing and model judgments also have variable exploration or results.

Specify affected files and commands, prerequisites, coverage, failure behavior, enforcement point, and validation cases. Preserve the project's established thresholds. Label new thresholds as proposed decisions with a rationale. Address analyzer errors and missing evidence separately from policy violations. Define explicit exceptions when needed; do not silently weaken rules to obtain a pass.

Identify the responsible maintainer for each exception, including trusted behavior the proposal deliberately preserves. Naming only the vulnerable handler's owner leaves the retained exception unowned. Reuse an established role, or mark ownership unresolved and propose a suitable role. Do not invent an organizational approval policy.

## Return reviewable changes and evidence limits

Present the smallest useful set of controls, why each matters, and how to verify it. Include a scoped patch or configuration example when repository evidence supports it. Mark placeholders and unresolved compatibility questions rather than presenting them as runnable configuration.

Keep proposed, configured, executed, and enforced states distinct. A green local command does not prove protected merges or deployment. Default to a proposal; apply changes only when the user's task authorizes implementation. Existing authorization remains valid. Do not enable services, upload code, alter remote protections, or deploy as a side effect of proposing controls.
