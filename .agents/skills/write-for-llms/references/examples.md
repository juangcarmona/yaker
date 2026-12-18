# Controlled-language examples

These are reviewed proposals, not mechanically correct reference strings. Each rewrite needs bidirectional comparison with its source. Fidelity is the gate; controlled language is the method; interpretability is the intended benefit.

## 1. Ambiguous instructions

Source:

> We should probably have a look at the authentication stuff and make sure everything works properly before moving forward with the deployment.

Proposed revision:

> We should review the authentication implementation and verify its behavior before deployment.

That proposal drops “probably,” chooses “implementation” for the vague “stuff,” and narrows “everything” to authentication behavior. The source does not establish those choices. A stricter revision is:

> Before deployment, we should probably review authentication and verify that everything works properly.

The idiom and redundant deployment phrase disappear; the tentative recommendation and shared timing remain. The scope of “authentication” and “everything,” the verification criteria, and whether verification is a mandatory deployment gate are unresolved. Do not invent a gate or pretend those ambiguities are solved.

## 2. Operational instructions

Source:

> If the workflow fails, give it another shot a couple of times, but don't keep doing it forever because we don't want to waste money.

Proposed revision:

> If the workflow fails, retry it a small number of times. Limit retries to avoid unnecessary costs.

“A small number” loses the source's approximate reference to two. The word “couple” can also be read as exactly two, so a strict revision should expose that uncertainty:

> If the workflow fails, retry it a couple of times. Limit retries to avoid wasting money.

The failure condition, retry behavior, bounded repetition, quantity expression, and cost motivation remain. “A couple” stays deliberately unresolved: ask whether it means exactly two retries or an approximate amount. Supply no maximum, budget, delay, backoff strategy, or implementation mechanism not established by context.

## 3. Technical terminology preservation

Source:

> We need some sort of mechanism to make sure that when RabbitMQ delivers the same message more than once, the consumer doesn't end up messing up the aggregate state.

Proposed revision:

> The RabbitMQ consumer must protect the aggregate state from incorrect changes caused by duplicate message deliveries.

The proposal states the desired protection clearly. A strict revision also keeps the source's explicit need for an unspecified mechanism, without reallocating the requirement or selecting an implementation:

> We need a mechanism to protect the aggregate state from incorrect changes caused by duplicate message deliveries to the RabbitMQ consumer.

RabbitMQ, consumer, aggregate state, duplicate message deliveries, and protection against incorrect state changes survive. The rewrite removes idioms and nested clauses. It introduces no deduplication store, exactly-once delivery guarantee, or blanket prohibition on state changes during duplicate processing.

## 4. Uncertainty preservation

Source:

> I think the router might be sending too many requests to expensive models when cheaper ones could probably do the job.

Proposed revision:

> Hypothesis: The router might send too many requests to expensive models. Cheaper models might produce acceptable results for those requests.

“Might” in the second sentence loses the “probably” qualification. A stricter revision preserves both uncertainty expressions and the author's perspective:

> I think the router might send too many requests to expensive models. Cheaper models could probably handle those requests.

The conditional relationship between those requests and the possible cheaper alternative remains. The source provides neither a routing evaluation nor a quality threshold. “Too many,” “expensive,” and the required task capability remain relative; report missing criteria when relevant rather than inventing numbers.

## Spanish with English technical terms

Source:

> A ver, que si el workflow falla, lo que quiero es que vuelva a intentarlo, pero que no se quede ahí en un bucle gastando tokens sin parar.

Revision:

> Si el workflow falla, vuelve a intentarlo. Limita los reintentos para evitar gastar tokens sin límite.

Unresolved: No se especifica el límite de reintentos.

The colloquial framing disappears. Spanish, workflow, tokens, the failure condition, retry action, and bounded resource use remain. No numeric limit is added.

Source:

> Debes efectuar una verificación de la idempotency del consumer de RabbitMQ antes del deployment.

Revision:

> Verifica la idempotency del consumer de RabbitMQ antes del deployment.

This is an instruction to the addressed agent, so an imperative retains its force. The English terms remain canonical; idempotency does not become deduplication.

## Precise text and misleading simplification

“Restart the worker only if the backup succeeds” is already precise. Keeping it unchanged is acceptable. “The operator should inspect the logs” must not become “Inspect the logs.” “Restart the message consumer” must not become “Restart the message.” Keep simultaneous actions simultaneous, and retain a shared condition on every action it governs. A shorter sentence can still be a semantic failure.
