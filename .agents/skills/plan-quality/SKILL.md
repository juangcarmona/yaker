---
name: plan-quality
description: Plan risk-proportionate quality assurance and a shared Definition of Done. Use to connect acceptance, preventive practices, tests, reviews, and delivery controls to concrete evidence and ownership.
license: MIT
metadata:
  author: Juan G. Carmona
  version: "0.1.1"
  category: quality-assurance
  recommended-scope: project
  supported-scopes: "user, project"
  context: "text, repository"
  agent-portability: agnostic
---

# Plan Quality

Plan how a product or change will achieve and demonstrate its required quality. Start with existing policy, actual risks, and the project's tools. Quality assurance spans understanding, design, implementation, verification, and feedback; no single scanner, test percentage, or final review proves quality.

## Establish the quality basis

Read approved requirements, quality attributes, organizational standards, current Definition of Done, test strategy, incidents, and delivery constraints. Identify users, failure consequences, and applicable security, accessibility, compatibility, performance, data-integrity, or recovery needs. Use supplied evidence; identify unknowns instead of inventing thresholds or obligations. Propose missing measures or thresholds with a rationale, clearly separated from established requirements.

Preserve existing minimum standards. Distinguish a shared Definition of Done from a particular item's acceptance criteria and from authorization or evidence for deployment. If policy needs changing, propose that decision to its owner; do not weaken the bar to fit current output.

## Select proportionate practices

Connect material risks to prevention, detection, or recovery practices at the earliest useful point. Consider acceptance examples, design review, contract and regression tests, relevant integration checks, exploratory testing, specialist review, and operational feedback. Choose by consequence and known gaps, not by an exhaustive catalog or a universal coverage target.

Use available mechanisms before introducing another tool or service. Small changes still satisfy known applicable policy, but need not trigger unrelated expensive checks. Missing policy evidence is not evidence that extra mandatory controls exist. For UI wording, consider affected translations, accessible names, and text fit before proposing broad suites. For changed behavior, choose observable oracles independent of the implementation; generated tests can reproduce the same mistaken assumption. Calibrate important regression checks against a known failure when feasible.

Read [the quality examples](references/quality.md) when defining Done, choosing checks, or interpreting enforcement. Reuse canonical project documents instead of creating a competing quality baseline. Keep specialized reviews distinct from general assurance.

## Make the plan verifiable

For each selected practice, identify the requirement or risk, owner, point of execution, expected evidence, and response to failure or missing evidence. Give repository-specific files and commands only when supported by inspection; otherwise identify them as proposals or unresolved setup.

Distinguish an instruction, configured check, observed run, and enforced control. A bypassable local hook is useful feedback, not proof of a mandatory merge gate. Skipped, failed, stale, or unsupported checks remain visible. Inspect actual integration settings before claiming enforcement; do not change remote controls as a side effect of planning.

Return only the plan elements the task needs. For a small edit, a few focused checks may suffice; do not manufacture a Definition of Done amendment, approval workflow, or hypothetical policy exception. Resolve behavior-defining questions before committing to that behavior, while allowing independent investigation and local exploration. Apply changes only within the user's existing authorization. A plan neither certifies the product nor grants permission to merge, release, or deploy it.
