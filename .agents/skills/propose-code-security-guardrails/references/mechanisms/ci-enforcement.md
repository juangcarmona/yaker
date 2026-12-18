# CI and delivery enforcement

Read this guide when a proposed control must block integration or deployment. Inspect the actual CI provider, protection settings, and required execution paths. Tool installation, report upload, and mandatory enforcement are separate facts.

## Preserve the decision

Keep analyzer or test exit status through wrappers, pipes, report conversion, and artifact upload. Inspect `continue-on-error`, `|| true`, optional jobs, and aggregation logic. Distinguish a policy violation from a tool error. Both should prevent a mandatory security control from declaring success until policy permits a specific exception.

Validate that analysis completed for the expected languages and projects. Reject missing, malformed, wrong-revision, or unexpectedly empty reports where a report is required. Zero findings with confirmed coverage differs from zero analyzed files. Identify tool/rule configuration and advisory-source freshness so retained evidence can be interpreted.

Check path filters, reusable-workflow callers, forks, bot PRs, and merge queues relevant to the repository. A conditional job can leave part of the delivery path unchecked. A required aggregator must account for required checks that were skipped or cancelled; accepting only the successful jobs is insufficient.

## Bind the control to the operation

For protected merges, verify the required check or code-scanning rule, its producing workflow, target branch, thresholds, and bypass settings. If remote settings are unavailable, report enforcement as unverified. A local workflow patch can prepare integration without establishing branch protection.

GitHub code-scanning merge rules and ordinary required status checks have distinct semantics. GitHub documents exceptions for merge queue groups and Dependabot PRs analyzed by default setup, and limits alert blocking to locations in the PR diff. Recheck current provider documentation before designing around these rules. Do not infer repository-wide historical coverage from a PR gate.

For deployment, bind the decision to the exact artifact digest and applicable source revision. Verify that promotion requires that decision and cannot silently substitute another artifact. Account for evidence freshness when a vulnerability database changes after the build.

## Test control failures

In a disposable validation setup, exercise a violating case, corrected case, analyzer failure, missing or malformed evidence, and a skipped required producer when applicable. Retain the expected nonzero result and actual outcome. Do not insert intentionally vulnerable code into production to test a gate.

Use bounded timeouts and appropriate isolation for untrusted code. Avoid workflows that execute untrusted PR content with privileged tokens. Pin selected tools and actions according to the repository's dependency policy. Exception records should identify the risk, scope, reason, authority, and expiry or review condition where applicable; never auto-dismiss findings merely to make CI green.

## Primary reference

[GitHub code scanning merge protection](https://docs.github.com/en/code-security/concepts/code-scanning/merge-protection), reviewed on 2026-12-05. This is one provider example, not a dependency of the skill or proof that a target repository enables it.
