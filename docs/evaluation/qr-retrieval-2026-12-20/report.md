# Retrieval trial — 2026-12-20

## Result

This is an exploratory baseline. The labels are candidates and still need the product owner's review.

| Check | Result | Target |
| --- | ---: | ---: |
| Identifier queries, text mode | 0/10 | at least 9/10 |
| Identifier queries, semantic mode | 5/10 | diagnostic only |
| Paraphrase queries, text mode | 0/10 | diagnostic only |
| Paraphrase queries, semantic mode | 5/10 | at least 8/10 and above text |
| Returned excerpts matching their cited source revision and lines | 200/200 | 100% |

Semantic search beat text search on the paraphrases, but missed the 8/10 target. The current query set did not meet the relevance thresholds.

On 21 December, the recorded results were scored again using the complete expected line range, as required by QR-RETRIEVAL. The original calculation counted partial overlaps, which gave 1/10 for identifier text search and 7/10 for identifier semantic search. The corrected calculation gives the table above. The original `results.json` and questions have been preserved. The new `score.json` records the corrected hits and can be reproduced from the repository root:

```sh
python3 scripts/fetch-evaluation-documents.py docs/evaluation/qr-retrieval-2026-12-20
python3 scripts/score-retrieval.py docs/evaluation/qr-retrieval-2026-12-20
```

Traceability was recorded during the original API run. The scoring script uses those recorded checks and the source revision. It cannot check excerpt text again because the original results file stores locations and flags only.

## Trial setup

- Documents: 37 Markdown/MDX files, 284,208 bytes. See `snapshot.json` for each source commit, URL and SHA-256 digest.
- PDaC.dev source: `product-definition-as-code/product-definition-as-code.github.io` at `222c8d754627720f5eee46e64d7ab9916d6c6a17`.
- ProductShape source: `juangcarmona/productshape` at `464259a7f1f7ba0b7576fb1fa18578f0d6e521ae`.
- Profile: `bge-m3-q8_0-gguf-r1`, 1024 dimensions, served as `bge-m3-local` through LiteLLM.
- Yaker indexed and searched in a separate Compose project with its own database and journal. Authentication used short-lived local test keys and the provisional issuer, not Keycloak.
- To fit the BGE server's physical batch limit, this run used a temporary Markdown passage size of 200 characters, 40-character overlap and embedding batch size 1. These are experiment settings, not the production defaults.

## Other checks

- A request without a token returned `401`.
- A second consumer's search returned no documents from the trial consumer.
- A published canary was withdrawn with `204`; neither text nor semantic search returned that source afterwards. Semantic search returned five unrelated passages for the canary query.
- All 200 returned excerpts matched the frozen source text, revision and line range. No foreign or withdrawn source appeared.

## Blockers found

The repository's default 1200-character passage size produced a 154-token input for the BGE endpoint. llama.cpp rejected it because its physical batch size is 128. The readiness probe uses two short inputs, so it passed while real document indexing failed. The trial override let indexing proceed, but a normal upload with the current default remains unqualified.

A clean Docker rebuild also failed: `cargo build --locked` reported that `Cargo.lock` needed an update. This run used the Yaker image built from the same checkout before the clean rebuild was attempted. The clean-build failure needs to be resolved before treating this setup as reproducible.

## Next

Review the candidate labels in `questions.json`, then fix and re-run with the intended production passage settings. The two measured gaps are text lookup by identifier and semantic retrieval of paraphrases. Keep the frozen documents and query set unchanged while comparing configurations.
