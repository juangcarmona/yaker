# Decision-focused analysis

Use this guide to challenge an incomplete proposal or resolve conflicting answers. Keep questions proportional to their effect on the problem.

## Work from consequences

Ask what outcome matters, who experiences the problem, what happens today, and what evidence demonstrates the gap. Then examine scope and constraints. A decision about mechanism should follow the constraints that make it necessary.

For a proposed retry mechanism, useful questions include: which failures are transient, whether a previous attempt may already have committed, and who bears the consequence of repeating it. A question about backoff syntax is premature when repeatability is unknown.

Ask a small set of independent questions together. Offer a recommendation with reasons, including what could invalidate it. If an answer changes the premise, update the dependent questions rather than continuing an obsolete checklist. Ask about decisions the user owns; retrieve available facts yourself.

## Worked example

Request: “Checkout is slow. Move it to microservices.”

Available evidence: the incident report attributes most delay to a remote payment call. The report contains no load test or timing breakdown for the rest of checkout.

Useful analysis: users experience checkout delay; the contribution of the payment dependency needs investigation. A service split is one proposed mechanism, with no established link to the observed delay. Inspect existing traces before asking the user for measurements already recorded. Ask which user-visible outcome matters and whether changing payment behavior is in scope. Mark any latency target as unconfirmed until supplied or agreed.

Poor analysis: prescribe a broker and three services, assert a database bottleneck, or invent a 100 ms acceptance threshold. Repeating the user's proposed mechanism is not evidence that it solves the problem.

## Stop with an honest boundary

Return a problem definition when the next design step can proceed without a hidden consequential assumption. If the payment provider's behavior is unavailable, state which conclusions depend on it and propose a bounded investigation. Do not keep interviewing about decisions irrelevant to the requested change. Do not present an unresolved diagnosis as an implementation instruction.
