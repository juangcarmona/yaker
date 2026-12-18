# Evidence and review disposition

Use the repository's severity and approval conventions when available. Describe impact and uncertainty rather than inventing a universal scoring system.

## An actionable defect

“`delivery.py:48`: When the final send fails, the loop ends without raising or returning the failure. The caller treats `None` as completion and can mark the invoice delivered. Propagate the final error and add an exhaustion test.”

This identifies a location, trigger, consequence, and proportionate correction. Confirm the caller's behavior before asserting that consequence. If the caller has not been inspected, report the narrower established issue and identify what still needs checking.

## A design suggestion

“These handlers apply the same discount policy. A shared policy function could reduce the chance of their eligibility rules drifting.”

This remains a suggestion until shared domain meaning and a concrete maintenance problem are established. Identical syntax in unrelated policies does not prove a defect. A missing factory or a preferred naming convention is not automatically a blocker.

## Questions and positive feedback

Ask when a missing requirement prevents a correctness judgment. Explain the decision that depends on the answer. Point out a specific useful test or boundary when it helps the author retain good work; avoid generic praise and mandatory positive-comment quotas.

Discuss behavior and consequences respectfully. A suggested correction should not quietly expand the feature or prescribe an unrelated architecture.

## A shortcut is a claim

A public endpoint removes its ownership check with the comment `shortcut: trusted users; revisit at 1,000 users`. A request from a different owner can now read the record. Report the concrete authorization defect even with one user; the comment does not establish trust or permission to change the requirement. In contrast, a documented in-memory cache limit within the authorized workload is not automatically a blocker. Establish its actual consequence.

## Verification evidence

`pytest --collect-only` lists tests without running their assertions. `pytest || true` can return a successful shell status after tests fail. Report what the supplied output establishes. If a required check remains unverified, use insufficient evidence; do not invent a code defect to justify that conclusion. Correct, scoped code can remain unchanged while its verification gap is resolved.

## Readiness criteria

- **Changes needed:** Established defects or unmet required checks justify withholding approval.
- **Ready:** The reviewed scope meets the applicable criteria, with no known blocking finding and explicit limitations.
- **Insufficient evidence:** An important requirement, path, or check remains unverified, preventing a supported readiness judgment.

Distinguish a required check from an optional check that is unavailable. Neither no findings nor green CI alone establishes readiness. An incomplete review must not be reported as a complete approval. Conversely, non-blocking improvements do not justify holding correct code for perfection.

Record the base and head revision. If new commits arrive, inspect their effect on prior findings and evidence before submitting. State what was inspected or run; do not infer review depth from elapsed minutes or diff size.

## Source

Original guidance informed by Juan G. Carmona's [PR and review article](https://jgcarmona.com/es/crear-pull-requests-revisiones-codigo/), published 2025-06-24. Its focus on understanding, useful feedback, and proportionate approval informs this recipe.
