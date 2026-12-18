# Preservation review

For each meaningful statement, compare actor, action, object, modality, polarity, condition, quantity, unit, ordering, exception, and evidence status. A rewritten statement can span sentences; check their combined meaning. Verify the reverse direction to detect added claims. Word overlap and embedding similarity cannot establish logical equivalence.

Fidelity is a hard gate, not the writing objective. Once it passes, separately check whether controlled technical language removed avoidable complexity. The priority order is semantic fidelity, technical correctness, logical precision, terminology consistency, clarity, conciseness, and stylistic consistency. Never trade a higher priority for a lower one. Compare meaning, not identical wording.

## Examples

### Known actor and procedure

Source: “The operator must perform a verification of the backup before restarting the worker, except during an approved recovery drill.”

Revision: “Except during an approved recovery drill, the operator must verify the backup before restarting the worker.”

The actor, obligation, order, and exception remain together. “Verify the backup. Restart the worker.” would lose the exception and force a restart.

### Unresolved reference

Source: “When the gateway contacts the worker, it must log the response.”

Review: “It” could mean the gateway or the worker. Ask which component must log the response. Retain the sentence until the actor is known.

### Domain distinction

Source: “Reset the counter; restart the service only if the counter remains above 5.”

Revision: “Reset the counter. Restart the service only if the counter remains above 5.”

Reset and restart describe different actions. Changing “above 5” to “5 or more” would change the boundary. Removing “only” would change the condition.

### Uncertainty

Source: “The cache may explain the delay, but we have not reproduced the failure.”

Revision: “The cache may explain the delay. We have not reproduced the failure.”

Do not claim that the cache caused the failure or that a test confirmed it.

## Domain exceptions

Use consistent local terminology, rather than a universal approved dictionary. Keep technical nouns and verbs, including multiword names, when simplification would lose precision. Keep a domain's exact symbols, equations, syntax, casing, and contractual quotations. If a legal, safety, or scientific claim needs subject expertise, flag the question for that expertise; fluent wording is not evidence.

Short sentences and paragraphs, explicit actors, and stable terminology are controlled-language techniques. They are review heuristics here, without fixed sentence-length compliance claims or a reproduced ASD-STE100 dictionary.

In particular, keep simultaneous actions concurrent, keep shared conditions on all governed actions, and preserve the scope of exceptions after splitting text. Do not promote a recommendation into an imperative or a description into an instruction. See [the complete examples](examples.md) for controlled-language improvements that retain unresolved ambiguities.
