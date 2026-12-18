# Product decisions, priorities, and learning

Use this guide when evaluating requests, building a roadmap, or deciding whether a feature is ready to enter delivery.

## Frame value before a mechanism

Request: “Add an AI dashboard.” Evidence: support staff spend time finding failed invoice deliveries. No interviews establish which dashboard would help.

Describe the user and task, inspect available support and usage evidence, and identify the current failure-recovery path. Compare a dashboard with smaller alternatives such as a filter or targeted notification. A proposed experiment can test whether staff find and resolve the relevant failures. The request supplies no time-saving target, sample size, or success threshold; propose these for a decision rather than presenting them as facts.

## Make priority decisions explicit

For each candidate, identify the outcome, evidence strength, expected benefit, dependency, effort uncertainty, and downside. A compliance obligation or severe user failure can outweigh an attractive feature; establish the obligation rather than inventing one. If a scoring method is requested, expose its inputs and assumptions. A fabricated numeric ranking is less useful than an honest comparison with one unresolved question.

Separate a roadmap option from a commitment. Choose slices that test value or deliver a coherent user capability. Do not create a backlog item for every artifact or treat technical implementation steps as independent product outcomes. Link work to the accepted definition, or to an explicitly proposed Product Change when the intent is not yet accepted.

## Preserve canonical meaning

An accepted refund rule says 30 days. A request proposes 14 days. Draft a Product Change with the proposed complete rule and affected use cases, inspect the impact graph and consumers, and keep approval explicit. A backlog ticket must not silently overwrite the accepted rule or declare the policy already delivered.

If production currently rejects refunds after 14 days, record the discrepancy and evidence. Investigate whether code or definition should change; do not assume production is the desired product. The decision belongs to the authorized product owner.

## Close the learning loop

Keep a hypothesis, its proposed measure, and observed outcomes distinct. A merged definition, a released implementation, and an observed user outcome each require their own evidence. Report whether evidence supports changing priorities, investigating further, or proposing a Product Change. Do not claim causation from a coincident metric movement.
