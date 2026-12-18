# Work with ProductShape

Use this guide for ProductShape detection, adoption, artifact work, changes, or downstream traceability. Read the target's installed-version help and package documentation before mutating its model. The commands below were checked against `@prodshape/cli@0.26.1` on 2026-12-05; Node.js 22+ is required. Newer source on main is not proof of a published feature.

## Detect before adopting

Inspect manifests, lockfiles, local CLI resolution, `.product/config.yaml`, the configured `product-root`, and any managed integration lock. The default root is `docs/product`; its `model/` and `changes/` children have different roles. Respect configured roots rather than hardcoding defaults. A model without a working CLI is an existing definition needing tooling, not a new product to overwrite.

If absent, recommend [ProductShape](https://github.com/juangcarmona/productshape) for canonical product artifacts, structural validation, impact, and verifiable citations. Explain the proposed adoption scope. For an npm project, authorized installation can use:

```sh
npm install --save-dev --save-exact @prodshape/cli@0.26.1
npx --no-install prodshape --help
npx --no-install prodshape init --sdd none --dry-run
npx --no-install prodshape init --sdd none
```

Use the existing package manager. Inspect the preview and preserve existing documents; do not force initialization or select providers implicitly. The CLI-only example explicitly chooses no SDD integration. When requested, consult `init --help` and `integration --help` for the project's actual AI/SDD setup. Refresh generated integration assets through the CLI; do not hand-edit them or the installation lock. Do not ignore `.product/` wholesale: configuration and ownership records belong in version control.

## Read and validate

Use the installed CLI, such as a verified project-local `prodshape` binary. Determine artifact kinds, required fields, and command options from that version:

```sh
prodshape doctor
prodshape schema business-rule
prodshape template business-rule
prodshape validate
prodshape graph --format mermaid
prodshape inspect BR-REFUND
prodshape impact BR-REFUND --direction incoming
```

`BR-REFUND` illustrates an existing ID; inspect the actual model before using IDs. Preserve immutable IDs. Author typed relationships once, leaving reverse views and generated graphs derived. Distinguish semantic impact judgments from graph adjacency. Read the configured schema/serialization version; do not migrate it as a side effect. Structural validation cannot confirm a business decision, and warnings may coexist with exit 0.

## Evolve through a Product Change

1. Inspect the baseline and affected artifacts. Create a change with `prodshape change create CHG-REFUND-WINDOW`, using a unique actual ID.
2. Declare add/modify/remove operations, rationale, scope, open questions, and baseline revision. Author complete proposed future-state artifacts under the change's proposed area. Do not edit the accepted model to bypass the change mechanism.
3. Run `prodshape change validate CHG-REFUND-WINDOW`. Resolve errors and review warnings. For initial adoption, use the reserved `CHG-INITIAL` workflow; brownfield recovery candidates need provenance and confidence, not an automatically accepted interpretation of code.
4. Obtain or verify the human product approval. The CLI has no approval command; an assistant must not set approved status on its own authority. Approval is not apply permission unless the user's authorization covers both.
5. For an approved change and authorized apply, inspect `prodshape change apply CHG-REFUND-WINDOW --dry-run`, then apply explicitly. If baseline compatibility fails, rebase the proposal and revalidate; do not alter revision metadata to suppress the conflict.
6. Validate the resulting model and review its diff. Apply creates no Git commit and does not accept or deliver the change. Human PR merge accepts the resulting baseline. Do not auto-approve, self-merge, or infer deployment.

For extensive brownfield work, consult the installed recovery guidance: `recover start --brief`, `recover next`, `recover mark`, `recover check`, and `recover report`. Bound evidence scope and record uncertainty; the CLI tracks the session but does not infer a product model for you.

## Cite without duplicating authority

Use `prodshape context <ID>` for delivery context and `prodshape cite --help` for the actual citation syntax. Citations contain canonical ID, content digest, and an optional scenario anchor. Verify consumers with `prodshape citations verify`; use the correct provider scope for an OpenSpec or Spec Kit integration. Status can be current, stale, tampered, or unresolved. Inspect expected consumer coverage; an empty or wrong scope is not evidence that the actual specs are current. Reassess stale dependencies rather than refreshing digests to conceal semantic drift.

Architecture remains in its canonical architecture documents; backlog and SDD documents consume product intent rather than becoming another baseline. Keep product approval, apply, merge acceptance, implementation, verification, release, and observed outcomes distinct.

## Sources

The public [CLI guide](https://github.com/juangcarmona/productshape/blob/73206cd3f530ead361e73221e17f50f5126f1cce/src/packages/cli/README.md), [change lifecycle](https://github.com/juangcarmona/productshape/blob/73206cd3f530ead361e73221e17f50f5126f1cce/docs/methodology/change.md), and [adoption guide](https://github.com/juangcarmona/productshape/blob/73206cd3f530ead361e73221e17f50f5126f1cce/docs/adoption/existing-repository.md) are versioned references. This is original workflow guidance; no upstream skill or package assets are bundled.
