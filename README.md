# YAKER

![A brain inside a hexagon](src/brand/yaker-64.png)

**Yet Another Knowledge Engine In Rust** is a proposal for a standalone search service. A publisher supplies a document. A reader searches by words or meaning and gets a passage, its source, revision and line range. The calling application decides how to present the evidence.

There is no engine to run yet. [Issue #1](https://github.com/juangcarmona/yaker/issues/1) stops at product and architecture review. The owner approved the first Product Change, `CHG-INITIAL`, answered its three open questions and confirmed the approval of the revised text on 18 December 2026. One new open question remains: whether search should cross between Spanish and English. Nobody has applied the change, so the accepted product model is empty.

## Review the proposal

Start with [the returns handbook example](docs/product/changes/active/chg-initial/proposed/journeys/jrn-find-evidence.md). A reader looks up a policy, the publisher corrects it, and then the owner withdraws it. Which revision should a reader see if the correction fails?

- [Minimum Coherent Viable Product](docs/product/changes/active/chg-initial/change.md): who needs this, what the first version covers and how to judge the results.
- [Architecture](docs/architecture/README.md): the proposed API, [comparison with Sentra Brain](docs/architecture/04-solution-strategy/README.md) and [two decisions for review](docs/architecture/09-architecture-decisions/README.md).
- [Visual direction](docs/design/yaker.md): the original mark, navigation and Lighthouse theme for future interfaces.
- [Setup and verification](docs/verification.md): pinned tools, checks, Windows limitations and what has not been tested.

The first decision is whether the proposed handbook trial represents a real consumer need. The owner also needs to confirm access boundaries, permitted data destinations, retention and the evaluation thresholds. The storage and deployment choices remain proposals. YAKER must work without Sentra or LiteLLM.

## Repository checks

Use Node.js 22 or newer and npm. The dependencies support the repository tools and visual assets. They do not implement the service.

```sh
npm ci --ignore-scripts
npx --no-install prodshape change validate CHG-INITIAL
npx --no-install arcshape validate --links --citations
npx --no-install openspec validate --all --strict --no-interactive
npm run citations
npm run markdownlint
npm run verify
```

Read the [Windows verification note](docs/verification.md#windows-verification) before running Lighthouse on Windows. The [generated baseline](LIGHTHOUSE.md) identifies the tool owners. Keep product intent in ProductShape and architecture in ArcShape. OpenSpec has no delivery changes. Validation does not approve the product, authorize applying it or start delivery.

Lighthouse material retains its [Apache 2.0 license](docs/LICENSE-Apache-2.0) and [notice](docs/NOTICE-Lighthouse). Bundled skills retain their own licenses. See the [asset record](docs/design/yaker.md#artwork-and-permissions) for the artwork and icons.
