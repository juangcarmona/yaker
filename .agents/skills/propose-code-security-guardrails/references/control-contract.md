# Control contract

Read this reference when specifying a control. Use the fields relevant to the risk; keep small proposals concise.

## Make the proposal executable and assessable

| Field | Required information when applicable |
| --- | --- |
| Risk | The source weakness or coverage gap, affected component, and security consequence. |
| Mechanism | Exact rule, test, configuration, tool/edition, and compatible version or pin strategy. |
| Integration | Files, command, required inputs, execution stage, triggers, and responsible maintainer. |
| Scope | Languages, projects, frameworks, dependencies, exclusions, and known blind spots. |
| Decision | What passes, what violates policy, and what leaves analysis incomplete. |
| Enforcement | What operation is blocked, by which mandatory setting, and any allowed bypass. |
| Exceptions | Each deliberately retained use, its narrow boundary, and responsible maintainer; distinguish ownership from any established approval authority. |
| Evidence | Revision, tool/rule configuration, scan scope, completion state, result, and artifact identity when relevant. |
| Validation | A failing case, a corrected passing case, legitimate behavior, and relevant failure-of-analysis cases. |

Use repository criteria when available. If severity thresholds, exception authority, or retention policy are missing, propose explicit choices and identify who needs to decide. Do not invent an accepted organizational policy.

For example, an application team can own the request-handler check while release maintainers own a trusted shell pipeline's narrow exception. Preserve those existing responsibilities. If the pipeline owner is unknown, identify that gap; assigning the handler's owner does not resolve it automatically.

## Choose the mechanism by the risk

A source-to-sink injection may fit a supported SAST rule. Known vulnerable dependencies require resolved-version analysis and an available advisory source. Secret checks need appropriate file/history scope and redacted evidence. An object-access flaw usually needs behavior tests with distinct identities and tenants; a generic scanner is not a substitute for that contract.

For native memory risks, consider compiler diagnostics and runtime-instrumented tests. Sanitizers require execution of instrumented code. Fuzzing explores inputs within its harness and budget. Neither a compile-only pass nor a completed fuzzing budget establishes universal memory safety. Propose additional profiles only when the target stack requires them.

Deployment controls should evaluate the actual artifact and applicable evidence. A source scan for another commit or a tag that moved is not evidence for the artifact being promoted. Re-evaluate known dependency vulnerabilities periodically because advisories change without source changes.

## Example: prevent another invoice authorization regression

Given a contract that users may read only their own tenant's invoices, propose tests for owner access, another owner, another tenant, missing authentication, and an absent invoice. Bind the test identity to trusted authentication context. Keep an authorized administrator path if the product defines one.

Use an isolated vulnerable variant to show that unauthorized-access tests fail. The corrected variant should pass those tests and preserve owner access. Add the test command to the relevant required CI job. Verify the remote required-check or equivalent setting separately before claiming enforcement. Handler tests with synthetic identities leave authentication and middleware integration unverified; propose endpoint tests when those boundaries are material.

## State claims precisely

Configured means files or settings exist. Executed means an observed run completed on an identified revision. Enforced means the intended operation actually depends on a required, non-optional decision. Report each state independently. A proposed control has no observed enforcement until its integration and protections are verified.
