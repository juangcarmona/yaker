# YAKER

![A brain inside a hexagon](src/brand/yaker-64.png)

**Yet Another Knowledge Engine In Rust** is a proposal for a standalone search service. A publisher supplies a document. A reader searches by words or meaning and gets a passage, its source, revision and line range. The calling application decides how to present the evidence.

There is no engine to run yet. The owner approved the first Product Change, `CHG-INITIAL`, answered its three open questions and confirmed the approval of the revised text on 18 December 2026. It was applied the same day: its 16 artifacts form the [product model](docs/product/model/), which becomes the accepted baseline when its pull request merges. One open question remains: whether search should cross between Spanish and English.

## Review the definition

Start with [the returns handbook example](docs/product/model/journeys/jrn-find-evidence.md). A reader looks up a policy, the publisher corrects it, and then the owner withdraws it. Which revision should a reader see if the correction fails?

- [Minimum Coherent Viable Product](docs/product/changes/completed/chg-initial/change.md): who needs this, what the first version covers and how to judge the results.
- [Architecture](docs/architecture/README.md): the API contract, [comparison with Sentra Brain](docs/architecture/04-solution-strategy/README.md) and [two accepted decisions](docs/architecture/09-architecture-decisions/README.md).
- [Visual direction](docs/design/yaker.md): the original mark, navigation and Lighthouse theme for future interfaces.
- [Setup and verification](docs/verification.md): pinned tools, checks, Windows limitations and what has not been tested.

The owner approved the first trial, the access boundaries, who answers for the text sent to the embeddings endpoint, retention and the evaluation thresholds. No endpoint, hosting platform or latency target is chosen. YAKER must work without Sentra or LiteLLM.

## Repository checks

Use Node.js 22 or newer and npm. The dependencies support the repository tools and visual assets. They do not implement the service.

```sh
npm ci --ignore-scripts
npx --no-install prodshape validate
npx --no-install arcshape validate --links --citations
npx --no-install openspec validate --all --strict --no-interactive
npm run citations
npm run markdownlint
npm run verify
```

Read the [Windows verification note](docs/verification.md#windows-verification) before running Lighthouse on Windows. The [generated baseline](LIGHTHOUSE.md) identifies the tool owners. Keep product intent in ProductShape and architecture in ArcShape. OpenSpec has no delivery changes yet. Validation checks structure; it does not accept the product or prove that anything works.

Lighthouse material retains its [Apache 2.0 license](docs/LICENSE-Apache-2.0) and [notice](docs/NOTICE-Lighthouse). Bundled skills retain their own licenses. See the [asset record](docs/design/yaker.md#artwork-and-permissions) for the artwork and icons.
