# Initialization and review evidence

Local review on 18 December 2026, Windows, Node.js 26.15.1 and npm 11.21.3. [Issue #1](https://github.com/juangcarmona/yaker/issues/1) defines the scope. The initialization review exercised no service, endpoint or deployment. The first engine came later; [Engine verification](#engine-verification) records its checks.

## Setup record

The [package manifest](../package.json) and [lockfile](../package-lock.json) pin the local tools. Commands below use those binaries unless noted.

1. Installed `@juangcarmona/lighthouse@0.16.0` in a temporary npm prefix with `--ignore-scripts`. Read the installed CLI guide and help. Direct `lighthouse init --name YAKER --profile visual-theme` printed its plan **and wrote the scaffold**. It did not wait for a separate apply. A subsequent explicit `--dry-run` in an empty directory matched all 150 planned paths. Use `--dry-run` first on a new repository.
2. Reviewed [the manifest](../lighthouse.json) and [projection](../LIGHTHOUSE.md). `lighthouse authorities --dry-run` reported no collisions. `lighthouse authorities --apply` created both layouts but failed its final adoption check before recording versions. After local installation, `lighthouse authorities --adopt-existing --format json` reported both ready. `lighthouse authorities --adopt-existing --apply` recorded ProductShape 0.26.1 and ArcShape 0.4.0 without rewriting provider files. A follow-up preview reported both adopted.
3. Created `CHG-INITIAL` with `prodshape change create`, then validated the proposed artifacts. Authored the [arc42 proposal](architecture/README.md) against those proposed IDs. The owner later approved the change; it was applied as described in [Apply of CHG-INITIAL](#apply-of-chg-initial).
4. The first `prodshape integration add openspec --dry-run` required an OpenSpec workspace. Pinned OpenSpec 1.11.0 and ran `openspec init --tools none --no-copilot-cloud --no-animation`. Reviewed the second dry run, then ran `prodshape integration add openspec`. ProductShape wrote 11 files, including the [configuration](../openspec/config.yaml), two schemas and an [inactive CI example](../.product/integrations/openspec.ci.yml). No delivery spec or agent integration was added.
5. `lighthouse profiles --format json` confirmed `visual-theme` for the proposed Rust and CSS surfaces. There is [no Rust profile](architecture/02-constraints/README.md). The same-version `lighthouse upgrade --scope harness --dry-run` identified only the regenerated projection for recording. `--apply` refreshed its ownership hash. All 86 recorded file hashes matched. The SDLC package is 0.34.1 and UI is 0.2.2. No worker or automation was enabled.

The project text follows [write-like-human 0.1.2](../.agents/skills/write-like-human/SKILL.md), recorded in the [source register](../.agents/skills/lighthouse-audience-guidance/sources.json). Provider templates, instructions and version records remain under their respective tools.

## Local results

| Check | Observed result |
| --- | --- |
| `prodshape doctor`, `prodshape integration check`, `prodshape integration update --check` | Healthy configuration and OpenSpec integration. No managed integration drift. |
| `prodshape validate` | Before apply: zero errors or warnings across zero accepted artifacts. After apply: zero errors or warnings across 16 artifacts. |
| `prodshape change validate CHG-INITIAL`, `prodshape change list`, `prodshape change apply CHG-INITIAL --dry-run` | Before apply: one approved change, 16 additions, zero errors and one warning: `PRODUCT108`, for the cross-language question the owner added when confirming the approval of the revised text. The dry run exited 0 and wrote nothing. After apply, `change list` reports no live changes. |
| `arcshape validate --links --citations` | 12 sections, no diagnostics. Zero canonical citations. After apply, architecture links point to the [product model](product/model/). |
| `arcshape site build --out <temporary-file>` | Rendered 12 sections and one diagram locally. After adding the diagram's accessible title, the renderer needed a browser. Set `PUPPETEER_EXECUTABLE_PATH` to installed Edge because bundled Chrome was absent. No publication. |
| `openspec schema validate product-change` and `openspec schema validate product-recovery` | Both schemas valid. |
| `openspec validate --all --strict --no-interactive --json` | Exit 0, zero changes and zero specs. No delivery behavior was validated. |
| `prodshape citations verify --provider openspec --format json`, `npm run citations` | Exit 0, zero documents and zero citations. No real dependency has been verified. |
| `npm run markdownlint`, `node scripts/lighthouse-guard.mjs verify` | Passed. The pinned 0.23.3 Markdown tool checked 48 files. |
| `lighthouse verify --format json` | With the Windows launch adaptations below: exit 0, nine passed, two not applicable, two recommended checks unconfigured, no blockers. Capability adoption and delivery evidence remain unconfigured. Standalone CSS scanning and the GitHub profile are not enabled. |

For future specifications, first inspect an accepted artifact with `prodshape inspect <ID>`. Generate the payload with `prodshape cite --id <ID> --digest <digest>` and an optional `--anchor` for a scenario. Follow the scope and placement rules in [the managed configuration](../openspec/config.yaml). Verify OpenSpec structure and citation coverage independently, and run `npm run citations` before merging. A stale citation is reported but does not block; see [Stale citations](#stale-citations). Do not cite the proposed files as accepted facts.

## Apply of CHG-INITIAL

On 18 December 2026 the owner authorized implementation and push ("Si a todo! Dale, implementa, sube"). On branch `docs/1-apply-chg-initial`, `prodshape change apply CHG-INITIAL` added 16 artifacts under [the product model](product/model/), set the change to `applied` and moved it to [changes/completed](product/changes/completed/chg-initial/change.md). It reported a product diff of 16 added, 0 modified and 0 removed, and zero affected citations. It committed nothing; the branch carries the result. Links in the README and the architecture moved from the proposal folder to the model. `prodshape validate` and `arcshape validate --links --citations` exited 0 afterwards.

The owner also accepted [ADR-0001 and ADR-0002](architecture/09-architecture-decisions/README.md) and chose to let the agent merge pull requests once CI passes. Merging this branch accepts the baseline under that delegation. Apply and merge say nothing about implementation, which follows in its own pull request.

## OpenSpec intake rule

[The OpenSpec configuration](../openspec/config.yaml) has one project-owned rule under `rules.proposal`. It tells an agent to gather a proposal's starting evidence with `prodshape context <ID>... --depth 1` and to read other model files only to resolve a named uncertainty. In a disposable copy with the proposed change applied, the projection for `UC-SEARCH` was 3,917 bytes against 16,146 bytes for the 16 model files.

ProductShape's managed rule that asks for a read of the whole model stays. Removing it made `prodshape integration check` exit 1 with `PDaC rules missing for: proposal`, and `integration update` would restore it. The project rule therefore narrows that step by instruction and cannot enforce it. In the same copy it survived `integration check`, `integration update` and `doctor`, and the file grew from 8,740 to 9,542 characters. Whether agents follow it, and whether it lowers their reading cost, has not been measured. A lasting fix needs a change in ProductShape.

After the apply, `prodshape context UC-SEARCH --depth 1` printed 4,004 bytes and exited 0.

## Architecture and design pointer

The owner decided that OpenSpec should not reference ArcShape. It only needs to know that the architecture documentation, the designs and the technical decisions are in one organized place. [The configuration](../openspec/config.yaml) therefore carries a project-owned paragraph after the managed context block and one rule under `rules.design`. They name the [arc42 index](architecture/README.md), the ADR folder with its status table, and the `docs/design` files. They tell an agent to link to a section or ADR in plain Markdown, never to cite or copy architecture, to rely only on accepted ADRs, and to name the ADR to add or revise in a proposal instead of settling a structural choice in `design.md`.

The paragraph points at the index and the ADR folder, not at individual sections, so renaming a section in ArcShape does not make it wrong. `arcshape validate --links --citations` reports 12 valid sections, which is the only evidence for "organized" here. Both ADRs were accepted on 18 December 2026. The rule does not tell an agent how to declare a `design.md` that only links architecture. The standing approval covers `tasks.md` only, so such a file needs a human-approved exemption or no `design.md` at all. `integration check`, `integration update --check` and `doctor` still exit 0.

## Stale citations

A citation records the digest of a product artifact when a specification was written. If the artifact changes, the citation is stale: the specification may no longer say what the product says. ProductShape reports this as warning `PRODUCT061`. If the product removes the artifact, the citation no longer resolves, which ProductShape reports as error `PRODUCT060`.

Product and code move at different speeds. Someone can change the product in a pull request while a feature is still being built, and the implementation then diverges from the intended behavior. The owner asked for that divergence to stay visible without stopping delivery: "debe quedar el warning pero no debería impedirme entregar la funcionalidad en la que estoy trabajando". This replaces the earlier lean toward a hard rule and a pre-commit hook. The owner then agreed that a citation to a removed artifact should be a separate warning ("warning aparte").

`npm run citations` ([the script](../scripts/pdac-citations.mjs)) and the [pull request workflow](../.github/workflows/pdac-citations.yml) therefore report a stale citation and an unresolved one as two distinct warnings and exit 0. Under GitHub Actions the script also writes a `::warning` annotation on the cited file and line, so a green job does not hide them. The script still exits 1 for any other error in the document, such as a missing scope declaration. In a disposable copy it passed without warnings on a current citation, passed with a stale warning, passed with an unresolved warning, passed with both in one document and failed on a `tasks.md` without a scope declaration. Tampered citations were not tested. Archived changes are not scanned.

The managed `apply` and `archive` guidance in the OpenSpec configuration says to fix every stale or unresolved citation and to archive only when every citation is current. That contradicts this policy, so each list starts with a project-owned override: report them in the final message, refresh a digest only after re-reading the artifact, and keep fixing tampered citations, unclassified documents, bound documents without citations and exemptions without a reason. The managed lines stay, so the override works by instruction only. In a disposable copy `integration update` restored a deleted managed archive line and kept the override; `integration check` did not notice the deletion.

Two limits follow:

- `validation.warnings-as-errors` stays `false`. With `true` and `CHG-INITIAL` approved, `prodshape validate`, `change validate`, `change apply --dry-run` and `citations verify` all exited 1 on the open-questions warning, even with zero documents.
- A mistyped ID now only warns, because the script cannot tell it apart from a removed artifact. Citations come from `prodshape cite`, which makes a typo unlikely, but nothing prevents one.

The raw `prodshape citations verify --provider openspec` still exits 1 on an unresolved citation. Only `npm run citations` follows this policy.

The workflow passed on the pull request that applied `CHG-INITIAL` and on `main` after its merge. Neither run had a citation to check. The [retrieval service change](../openspec/changes/add-retrieval-service/proposal.md) is the first with citations. A warning that nobody reads changes nothing, and replacing a digest without re-reading the artifact defeats the check. No tool can detect either.

## Exemptions for tasks.md

On 2026-12-18 the owner chose a standing approval: "B, menos ruido y riesgo medio, si y solo si es necesario intervención humana se pide". A second project-owned rule, under `rules.tasks` in [the same configuration](../openspec/config.yaml), lets a `tasks.md` that only lists work items declare `pdac-scope: none` with a fixed reason and no further approval. If a task restates product behavior or a business rule parameter, such as a limit or a threshold, the document cites that artifact instead. An agent asks a human only when a task needs behavior the product definition does not describe or contradicts it. The verifier checks that a reason exists, not that it is true, so the risk is that a task list hides a product dependency. Review exempt files when a change is reviewed.

## Windows verification

Unmodified `npm run verify` exited 1 here. Lighthouse 0.16.0 imports a resolved Windows drive path as an ESM URL (`ERR_UNSUPPORTED_ESM_URL_SCHEME`). Converting that path to a file URL exposed a second issue: `spawnSync npm ENOENT` because the Windows npm entry points are scripts. `npm run markdownlint` itself passed.

For this run a process-local Node resolver converted absolute drive paths to file URLs. A temporary native `npm.exe` on that process's `PATH` forwarded the original arguments, streams and exit status to the installed Node `npm-cli.js`. Lighthouse caught inline HTML in the README through that launcher and exited 1. After switching to Markdown image syntax the same check passed. Neither adaptation altered an installed file or changed a check. The default Windows command still needs upstream support. The Linux CI workflow was not run.

## Engine verification

On 18 December 2026 the first engine was checked on Windows with Rust 1.100.1, Docker 29.10.2 and a local `pgvector/pgvector:pg17` container. It implements the [retrieval service change](../openspec/changes/add-retrieval-service/proposal.md). No real embeddings endpoint, token issuer or Linux runner was involved; the [Rust workflow](../.github/workflows/rust.yml) runs the same commands on Linux once the branch is pushed.

| Check | Observed result |
| --- | --- |
| `cargo fmt --all --check` | Exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | Exit 0 |
| `cargo test --locked -- --include-ignored` with `DATABASE_URL` set | 32 unit tests and 9 integration tests passed. The integration tests took 5.99 seconds. |
| `docker build -f infra/Dockerfile -t yaker:dev .` | Built. The release compile took about 58 seconds. |
| Image started without settings | Exit code 2 and the log line `refusing to start: YAKER_AUTH_JWKS_URL or YAKER_AUTH_JWKS_FILE must be set, but not both` |
| Image started with settings against a scratch database | `/health/live` and `/health/ready` answered `200`. A search without a token answered `401 unauthenticated`. With the embeddings endpoint unreachable, it logged a warning and still started. `docker stop` ended it with exit code 0. |
| `docker compose -f infra/compose.yaml config --quiet` with copies of the example settings | Exit 0 |

The integration tests start the real service in-process against PostgreSQL, a fake embeddings endpoint and locally signed tokens. Each test uses its own database. They map to the scenario anchors that the [specification](../openspec/changes/add-retrieval-service/specs/retrieval/spec.md) cites:

| Test | Scenarios |
| --- | --- |
| `access_is_scoped_and_checked_before_anything_changes` | Read access cannot change state; colliding keys stay apart |
| `input_is_bounded_utf8_text` | Default size boundary; unsupported input |
| `replacement_is_idempotent_and_atomic` | Identical retry; failed replacement; stale precondition |
| `withdrawal_stops_a_replacement_in_flight` | Withdrawal during replacement |
| `withdrawal_survives_a_restored_backup` | Restore after withdrawal |
| `withdrawn_text_is_erased_only_when_a_period_is_set` | Period elapsed; no period |
| `results_are_bounded_and_traceable` | Default limits; trace a result |
| `only_compatible_vectors_are_stored_or_compared` | Wrong length; other model; a new profile rebuilds the index |
| `text_search_survives_an_embeddings_outage` | Outage |

Two mutation checks tested the tests. With the journal replay disabled, `withdrawal_survives_a_restored_backup` failed, so the suite catches that regression. With the fence and lease check removed from the final publication step, every test still passed. A withdrawal deletes the pending job, so the worker stops at its next lease extension before it reaches that step. The fence is a second defense against a race that no test reproduces deterministically. Both mutations were reverted.

These results show that the engine meets its specification against a fake endpoint. They say nothing about relevance, latency, a real model's behavior or a production token issuer.

## Visual evidence and limits

The two PNGs matched the original Git blobs. The favicon retained all 34 SVG paths after trimming trailing spaces. A temporary headless Edge 159 sample loaded the [theme](../src/brand/theme.css) with Lighthouse UI and Lucide 0.525.0. The logos and favicon decoded. At 320 and 1280 CSS pixels in light, dark and both system preferences, the sample had no horizontal overflow. Tab reached the link and button, the focus outline measured 2 px and reduced motion set the button transition to 0 seconds.

| Contrast against the sampled background | Light | Dark |
| --- | ---: | ---: |
| Text on panel | 16.38:1 | 14.89:1 |
| Link on panel | 6.74:1 | 6.01:1 |
| Primary button label | 6.74:1 | 6.55:1 |
| Hover label and inline chevron | 9.93:1 | 11.00:1 |
| Focus outline on panel | 6.74:1 | 10.08:1 |

These observations cover a sample, not finished screens or a WCAG audit. There is no application visual suite, relevance benchmark or live embeddings contract test yet. Those results cannot be inferred from repository checks.
