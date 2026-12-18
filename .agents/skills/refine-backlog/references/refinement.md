# Refinement examples

Read this reference for overlapping requests, delivery slicing, or uncertain requirements. These examples illustrate decisions; they are not mandatory ticket templates.

## Similar words, different needs

An account owner requests an audit export for compliance. A support engineer requests a diagnostic export containing internal traces. Both say “export activity,” but their audiences, data boundaries, and acceptance differ. Preserve separate items and investigate shared implementation only after their contracts are clear. A common title is not evidence that they are duplicates.

If two requests cite the same approved rule, actor, output, and permission boundary, propose a single item with both provenance links. Preserve a constraint present in only one request. Flag contradictions rather than dropping the less convenient source.

## Slice an observable result

A report feature needs a view, a query, and access control. Three layer tickets can each finish while no authorized user can obtain a correct report. Propose a small usable report slice covering those responsibilities, then later slices for additional supported formats or filters when product intent supports them. Do not invent formats to make the backlog look complete.

An enabling migration can remain separate when it has its own verifiable compatibility contract. Record which later work depends on it. “Vertical slice” does not require bundling unrelated risks into one change.

## Investigation has an outcome

“Make search faster” supplies no workload, measurement, or acceptable latency. A useful next item may investigate representative searches and establish where time is spent. State the question, available observations, proposed scope, and result needed to choose a change. Propose any missing investigation budget; do not present it as approved.

Do not rewrite the request as “reduce p95 latency by 40%” without an authorized target. An investigation can be ready before a performance implementation is ready.

## Owner and scope

A product owner has approved discovery of recipient reminders, while an existing rule requires opt-in. Refinement can organize discovery and evidence gathering. It cannot turn a marketing request into approval of default-on reminders. Keep product-policy decisions with their owner, even if an agent could implement the alternative immediately.

For supervised work, present the smallest consequential decision to the available owner and continue independent analysis. For unattended work, preserve that decision as unresolved and restrict the proposed next activity accordingly. Do not create a second product baseline to bypass the missing decision.
