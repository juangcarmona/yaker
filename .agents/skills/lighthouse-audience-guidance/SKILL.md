---
name: lighthouse-audience-guidance
description: Select the packaged writing, engineering and interface skills for a Lighthouse task while preserving its command contract, evidence and authority.
---

# Select methods for Lighthouse work

A command is a wrapper that may compose several skills. Its accepted inputs, outputs, gates and authority remain the contract. Read the relevant packaged skill before doing the work; use its conditional references and compare the result with the original requirements and evidence.

## Choose the method

| Audience / artifact | Method |
| --- | --- |
| Human explanations: issues, PR summaries, proposals, reports and documentation | [write-like-human](../write-like-human/SKILL.md) → evidence comparison |
| Agent instructions: AGENTS.md, skills, prompts and documents reached through agent pointers | [write-for-llms](../write-for-llms/SKILL.md) → instruction comparison |
| Repository preparation, instruction scope and reference organization | [Lighthouse repository preparation](../lighthouse-repository-preparation/SKILL.md), composing [prepare-repo-for-ai](../prepare-repo-for-ai/SKILL.md) with the adopted baseline |
| Production implementation | [write-maintainable-code](../write-maintainable-code/SKILL.md) |
| Local responsibility or contract design | [design-software](../design-software/SKILL.md) |
| System boundaries, runtime, deployment or migration design | [design-architecture](../design-architecture/SKILL.md), using the installed ArcShape layout and capabilities |
| UI and visual work | [design-interfaces](../design-interfaces/SKILL.md) → accepted UI contract and visual evidence |
| PR preparation and candidate review | [create-pr](../create-pr/SKILL.md) and [review-pr](../review-pr/SKILL.md), according to the requested responsibility |
| Quality planning and candidate verification | [plan-quality](../plan-quality/SKILL.md) and [verify-change](../verify-change/SKILL.md), according to the stage |
| Security review or recurrence prevention | [review-code-security](../review-code-security/SKILL.md) or [propose-code-security-guardrails](../propose-code-security-guardrails/SKILL.md) |
| Discovery, refinement and preparation assessment | [analyze-problem](../analyze-problem/SKILL.md), [refine-backlog](../refine-backlog/SKILL.md) and [assess-readiness](../assess-readiness/SKILL.md), only where needed |
| Product priorities and post-delivery learning | [manage-product](../manage-product/SKILL.md) and [improve-process](../improve-process/SKILL.md), according to the task |

Availability does not require invoking the whole catalog. For mixed documents, review explanatory prose as human writing and review commands, constraints, ownership and completion criteria as instructions. Preserve normative specification language and its actual obligations. UI copy uses writing review; interface design review applies when visual or interaction work changes.

## Availability and source pins

The [source register](sources.json) records the canonical source, exact reviewed commit, entrypoint hashes, skill versions and MIT licenses. The package's `skill-catalog.json` inventories every upstream resource and hash. These complete skills ship in the SDLC npm package; workers read the same files under `/harness/skills/`. Project installations use `.agents/skills/` and retain the catalog at `.lighthouse/skills.json`.

The packaged methods require no global skill discovery, network access or host-specific installation. Read the pinned local entrypoint and the references its conditions require. Do not fetch a mutable branch, use a conflicting personal copy, or install a helper during a delivery run. A missing or corrupt required resource is an unavailable check with a maintainer repair action; never claim an unperformed review passed.

Record the method and source revision used in `result.output` or the review evidence, within the supplied schema. Keep routine method details out of public summaries. Update upstream-owned methods in their canonical repository, then use the repository synchronization script to select a reviewed immutable snapshot. Preserve each MIT license when distributing its resources.

## Code and architecture review

Select `review-pr` for candidate review and `verify-change` for acceptance evidence. Use the design methods only when the change needs those decisions. Trace affected callers, contracts, tests, configuration and exports. Preserve validation, errors, data, accessibility and concurrent-operation semantics. Review a proposed replacement against the required contract before choosing it for brevity.

Run required checks for the reviewed revision. Distinguish failed, missing, unavailable and pending-review evidence. Independent review, host isolation and merge authorization are supplied by their existing contracts; a skill does not create them. A reviewer's acceptance applies only to its bound candidate and cannot waive required checks.

## Authority and final comparison

ProductShape retains product intent, ArcShape retains architecture documentation and decisions, and the adopter retains its design and delivery decisions. Skill output cannot override product or architecture authority, expand scope, waive evidence or human approval, or grant merge, release or deployment permission. The trusted publisher retains remote effects and credentials; `create-pr` or `review-pr` inside a worker prepares only its authorized output.

Retain evidence, uncertainty, technical terms, delivery state, obligations, scope, negation, exceptions, numbers, owners and next actions. Keep links, commands, frontmatter, code and quoted errors accurate. Compare the result with the source in both directions. No claim may become more certain, mandatory, complete, tested, deployed or accepted through editing.

For visual work, the accepted Lighthouse UI contract governs tokens, native semantics, accessibility and required appearances and viewports. Inspect actual rendered evidence and relevant interactions. A design recommendation or screenshot does not establish required human visual acceptance; retain that decision in `pendingReview` when the contract requires it.
