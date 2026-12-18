# Quality planning examples

Read for Definition of Done, assurance choices, or control claims. Adapt these examples to the project's actual standards and risk.

## Shared quality and specific acceptance

A product's shared Done criteria include relevant behavior tests, applicable security checks, updated affected contracts, and inspectable evidence. One item's acceptance rule says archived records must not appear in an export. Keep the specific rule with the item's canonical requirements; do not replace the shared bar with that single example.

Meeting the quality bar can make an increment usable without proving it is deployed or produces the hoped-for business outcome. Keep those claims tied to their own evidence. Do not change the organization's minimum policy to declare an incomplete item Done.

## A useful test oracle

A duplicate-event fix changes both implementation and tests. Tests that merely copy the new branch's return values may agree with the code while violating an approved invariant. Derive cases from that invariant, including a successful path and the relevant duplicate or ordering failure. Where feasible, show that the previous defect fails the check and the correction passes it.

Mutation testing or property-based testing can be useful for difficult invariants; neither is mandatory for every edit. A high line-coverage number does not establish that the asserted behavior is correct.

## Proportionate prevention

A help-text correction can use its existing documentation checks and focused review. A change to payment state may also need transaction and retry checks. The difference follows from affected behavior, not a universal rule that all changes need the same suite. Preserve mandated checks in both cases.

If the workload or acceptable latency is unknown, record the missing performance decision. Do not invent a latency target or install a load-testing platform to make the plan appear complete.

## What actually blocks a bad change?

A hook runs tests locally, but can be bypassed. A CI job exists, but its test step allows failure. Remote branch settings are unknown. The observed facts support local feedback and configured CI; they do not prove protected merging. Propose a precise failure-handling change and a separate check of the actual remote integration.

For each proposed control, explain a valid case, a deliberate violation, and missing-tool or missing-report behavior. A scanner exit code alone may represent tool failure rather than a clean result. Record exceptions with their owner, reason, scope, and review condition. An exception is not a silent redefinition of Done.
