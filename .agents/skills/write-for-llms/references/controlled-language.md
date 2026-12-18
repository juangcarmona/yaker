# Controlled technical language in context

Read this when a simplified expression could change domain meaning or when a sentence target conflicts with a technical name. The method is simple technical language; fidelity is the hard constraint. A grammatical, faithful rewrite can still be ineffective if avoidable complexity remains.

## Ordinary words and domain words

Choose common words when they convey the same operation, scope, and guarantees. “Use” often replaces “utilize.” That does not justify replacing an API's `fetch` operation with `get`, or changing “abort” to “stop.” Technical verbs can imply different state transitions, cancellation behavior, or interface contracts.

Use the supplied glossary as the authority for local terminology. Keep different concepts separate, including the following pairs. The notes identify distinctions to check, rather than prescribing definitions that override a domain's glossary.

| Keep distinct | Check the domain meaning |
| --- | --- |
| Authentication / authorization | Identity versus access decisions |
| Concurrency / parallelism | Overlapping work versus simultaneous execution |
| Availability / reliability | Readiness for use versus dependable operation over time |
| Idempotency / deduplication | Repeated effects versus identifying or removing duplicates |
| Retry / restart | Repeating an operation versus starting a component again |
| Event / message | A fact that occurred versus a communicated unit |
| Deployment / release | Installing a revision versus making a version or capability available |
| Aggregate / entity | A consistency boundary versus an identifiable domain object |
| Validation / verification | Suitability for intended use versus conformance to specified requirements |
| Requirement / recommendation | Mandatory behavior versus advised behavior |
| Consistency / correctness | A defined consistency property versus satisfaction of the relevant specification |

Do not normalize two terms merely because they look similar. If equivalence is uncertain, identify both terms and ask whether they name the same concept.

## Sentence targets and exceptions

Prefer 20 words for procedures, 25 for descriptions, six sentences per paragraph, and three consecutive nouns per noun cluster. These are review targets inspired by controlled language, without compliance claims. Preserve necessary articles and connective words. A long technical name may remain intact; an unknown actor may remain passive. Report material exceptions briefly when useful for review.

Unpack a noun cluster only when its internal relationships are known. If a glossary defines a page as the place to reset a router administrator password, “router administrator password reset page” can become “the page for resetting the router administrator password.” Without that definition, the same words could name an established UI label; do not silently rename it.

Do not infer noun clusters from any sequence of long words. The bundled checker has no part-of-speech parser and cannot validate this target automatically.

## Procedures and descriptions

Source: “After having performed a verification of the configuration file, you should proceed with restarting the service, provided that no errors were detected.”

Revision: “After you verify the configuration file, you should restart the service if verification detects no errors.”

The actor still performs verification before the conditional restart. “Should” still recommends the restart. The verification method is unspecified; do not remove verification or invent its method. If context makes verification mandatory, retain that obligation. Reducing this to “If verification succeeds, restart the service” could both hide responsibility and promote the recommendation.

Source: “It is believed that the caching mechanism could potentially be responsible for the increase in response times.”

Revision: “The caching mechanism might explain the increase in response times.”

The explanation remains uncertain. If who holds that belief matters in context, retain that attribution. A possibility is not a measured cause.

## Other languages

Keep the source language unless translation is requested. In Spanish, simplify Spanish wording and sentence construction while retaining English technical terms such as workflow, consumer, idempotency, or deployment when they are canonical. Do not translate an API, label, glossary term, or quoted literal opportunistically. Judge active voice and natural word order using that language's grammar.

The checker supports English and Spanish whitespace-based structural cues. Only English receives English vocabulary cues. It does not infer grammatical voice, imperatives, technical equivalence, or noun clusters in either language.
