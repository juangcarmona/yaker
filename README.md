# YAKER

![A brain inside a hexagon](src/brand/yaker-64.png)

**Yet Another Knowledge Engine In Rust** is a standalone search service. A publisher sends a text document. A reader searches by words or by meaning and gets back passages with their source, revision and line range. The calling application decides how to present that evidence.

Visit the [YAKER documentation site](https://juangcarmona.github.io/yaker/) for the Product Explorer and Architecture Explorer.

The first version covers the [Minimum Coherent Viable Product](docs/product/changes/completed/chg-initial/change.md): publish, index, search and withdraw plain text and Markdown. The [follow-up search evaluation](docs/evaluation/qr-retrieval-2026-12-20/follow-up-2026-12-21.md) improved identifier search from 0/10 to 10/10 with 1,600-character Markdown passages. Semantic search still falls short of its target. The expected passages need the owner's review. The [roadmap](docs/roadmap.md) describes the work needed before a first real application workflow.

## Run it

You need Docker, a token issuer, an OpenAI-compatible embeddings endpoint and a list of the clients allowed to read or write each domain. LiteLLM can sit in front of the endpoint, but YAKER does not need it.

```sh
cp infra/config/yaker.example.env infra/config/yaker.env
cp infra/config/grants.example.toml infra/config/grants.toml
# Fill in both files, then:
POSTGRES_PASSWORD=change-me docker compose -f infra/compose.yaml up --build
```

[The settings example](infra/config/yaker.example.env) lists every `YAKER_*` variable with its default. YAKER refuses to start with a missing or invalid setting and names the variable. The service listens on port 8080. `GET /health/live` reports that the process runs and `GET /health/ready` that it can reach its database.

The embeddings profile names one combination of model, prefixes and dimensions. YAKER records it with every index and never mixes vectors from two profiles. To change model, choose a new profile ID: YAKER rebuilds the index in the background, text search keeps working, and semantic search answers `503 semantic_index_rebuilding` until the new index is ready. Reusing a profile ID for a different combination stops startup.

The withdrawal journal lives on its own volume. After a database restore, YAKER replays it at startup so that withdrawn sources stay withdrawn. Keep it out of the database's backups. Expiring old backups is up to the operator.

## Use the API

Open `/swagger-ui/` on the running YAKER service to explore and call the API. The OpenAPI 3.1 description is available at `/openapi.json`. The documentation is generated with [utoipa](https://docs.rs/utoipa/) and bundled with Swagger UI. Click **Authorize** and enter a token from the configured issuer before trying the source or search operations. The same client grants apply to requests from Swagger UI as to every other caller.

On Bastion, the development service is available through the private homelab service directory under `/yaker-dev/swagger-ui/`. The deployment and registry are maintained in [`infra.homelab`](https://github.com/juangcarmona/infra.homelab).

Every request needs a bearer token from the configured issuer. [The grants file](infra/config/grants.example.toml) maps the token's client to a consumer and to the domains it may read or write. Two consumers never see each other's sources, even when they use the same domain name.

Publish or replace a source:

```http
PUT /v1/domains/handbook/sources/returns.md
Authorization: Bearer <token>
Content-Type: application/json

{
  "revision": "2026-12-18",
  "mediaType": "text/markdown",
  "text": "# Returns\n\nItems can be returned within 30 days.",
  "reference": "https://intranet.example/handbook/returns",
  "expectedRevision": null
}
```

`expectedRevision: null` creates the source. To replace it, send the revision you expect to replace. YAKER answers `202` with an operation and a `Location` header. Poll `GET /v1/domains/handbook/operations/{id}` until `state` is `ready` or `failed`. Sending the same publication again returns the same operation. If a replacement fails, the previous revision stays searchable.

Search:

```http
POST /v1/domains/handbook/search
Authorization: Bearer <token>
Content-Type: application/json

{ "query": "how long do I have to return an item", "mode": "semantic", "limit": 5 }
```

```json
{
  "results": [
    {
      "text": "# Returns\n\nItems can be returned within 30 days.",
      "sourceKey": "returns.md",
      "revision": "2026-12-18",
      "reference": "https://intranet.example/handbook/returns",
      "startLine": 1,
      "endLine": 3
    }
  ]
}
```

`mode` is `text` for matching words or `semantic` for matching meaning. `limit` is optional. The text of each result is exactly the published lines from `startLine` to `endLine`. Text search keeps working while the embeddings endpoint is down.

Withdraw a source with `DELETE /v1/domains/handbook/sources/returns.md?expectedRevision=2026-12-18`. After the `204`, neither mode returns it.

Errors share one shape: `{"error": {"code", "message", "retryable", "requestId"}}`. [The API contract](docs/architecture/03-context-and-scope/README.md#technical-context) lists the status codes.

## Develop

The engine lives in [src/engine](src/engine/). Use a current stable Rust toolchain.

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test` skips the tests that need PostgreSQL. To run them, point `DATABASE_URL` at a server with pgvector whose user can create databases. Each test creates its own database and drops it afterwards.

```sh
docker run -d --name yaker-test-pg -p 55432:5432 \
  -e POSTGRES_USER=yaker -e POSTGRES_PASSWORD=yaker pgvector/pgvector:pg17
DATABASE_URL=postgres://yaker:yaker@localhost:55432/yaker cargo test -- --include-ignored
```

CI runs the same checks and builds [the container image](infra/Dockerfile).

## Review the definition

Start with [the returns handbook example](docs/product/model/journeys/jrn-find-evidence.md). A reader looks up a policy, the publisher corrects it, and then the owner withdraws it. Which revision should a reader see if the correction fails?

- [Product model](docs/product/model/): the accepted baseline since `CHG-INITIAL` merged.
- [Architecture](docs/architecture/README.md): the API contract, [comparison with Sentra Brain](docs/architecture/04-solution-strategy/README.md) and [two accepted decisions](docs/architecture/09-architecture-decisions/README.md).
- [Delivery change](openspec/changes/add-retrieval-service/proposal.md): the OpenSpec proposal, specification and tasks behind this version.
- [Visual direction](docs/design/yaker.md): the original mark, navigation and Lighthouse theme for future interfaces.
- [Setup and verification](docs/verification.md): pinned tools, checks, test results, Windows limitations and what has not been tested.
- [Search evaluation](docs/evaluation/qr-retrieval-2026-12-20/follow-up-2026-12-21.md): measurements, comparison with Sentra's model and how to repeat the run.

The owner approved the first trial, the access boundaries, who answers for the text sent to the embeddings endpoint, retention and the evaluation thresholds. The Bastion deployment uses BGE-M3 through LiteLLM. The service latency targets and cross-language search behavior are still open. YAKER must work without Sentra or LiteLLM.

## Build the documentation site

Run `npm ci --ignore-scripts`, set `PUPPETEER_EXECUTABLE_PATH` to the installed Chrome executable, then run `npm run build:pages`. To preview the site, serve `target/pages` with a static HTTP server and open `/yaker/`.

The [Pages workflow](.github/workflows/pages.yml) publishes only `target/pages/yaker` on pushes to `main`. It regenerates the explorers from the accepted product model and arc42 documents; edit those sources, not the generated HTML. In GitHub Pages settings, use **GitHub Actions** as the source. GitHub Pages hosts the documentation only, not the API.

## Repository checks

Use Node.js 22 or newer and npm. These tools check the product, architecture and specifications. They do not build the service.

```sh
npm ci --ignore-scripts
npx --no-install prodshape validate
npx --no-install arcshape validate --links --citations
npx --no-install openspec validate --all --strict --no-interactive
npm run citations
npm run markdownlint
npm run verify
```

Read the [Windows verification note](docs/verification.md#windows-verification) before running Lighthouse on Windows. The [generated baseline](LIGHTHOUSE.md) identifies the tool owners. Keep product intent in ProductShape and architecture in ArcShape. Validation checks structure; it does not accept the product or prove that anything works.

Lighthouse material retains its [Apache 2.0 license](docs/LICENSE-Apache-2.0) and [notice](docs/NOTICE-Lighthouse). Bundled skills retain their own licenses. See the [asset record](docs/design/yaker.md#artwork-and-permissions) for the artwork and icons. YAKER itself has no license yet.
