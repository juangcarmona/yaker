# Describe the change a reviewer will see

Read the current diff and the repository template first. Use a short description for a small change; add detail when behavior, compatibility, or operational risk needs explanation.

## Example

Title: “Preserve the final error when invoice retries are exhausted”

Description: “Invoice delivery returned an empty result after the final retry, hiding the original failure from the caller. The retry helper now propagates that failure after the configured retries. Existing attempt-count semantics remain covered by regression tests.”

Validation: “The targeted retry tests pass. The transport integration suite was not run because its test service is unavailable.”

Review focus: “Check whether callers map the propagated failure to the intended delivery status.”

This description names a trigger, resulting behavior, evidence, and a useful question. Use these claims only when the diff and observed checks support them. Link an actual issue if one exists; never fabricate one.

## Scope and evidence

A generated lockfile can dominate line count without adding the same review burden as a smaller business-rule change. Group changes by purpose, explain generated material, and provide a reading order when necessary. Do not slice one atomic migration into individually misleading PRs just to meet a size threshold.

If the scope changes during implementation, rewrite the title and description around the final result. Separate an actual check failure from an unavailable check. Mark a PR as draft when the work or required evidence is incomplete under the repository's rules.

Preparing the PR, publishing it, getting approval, merging, and releasing are separate actions. Report their actual state. The PR body should help a reviewer assess the change without needing the conversation that produced it.

## Source

Original examples informed by Juan G. Carmona's [PR and review article](https://jgcarmona.com/es/crear-pull-requests-revisiones-codigo/), published 2025-06-24. The skill implements a portable workflow rather than reproducing the article or its platform feature table.
