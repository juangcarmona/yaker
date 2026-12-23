# Restricted search for the Documents pilot

[CHG-RESTRICTED-SOURCE-SEARCH](../../product/changes/active/chg-restricted-source-search/change.md) is a ProductShape draft. [ADR-0003](../09-architecture-decisions/ADR-0003-filter-authorized-revisions-before-ranking.md) and this HTTP contract are proposals. The worktree contains an executable experiment for synthetic data. Promotion requires human ProductShape approval, authorized apply and acceptance of the resulting definition.

## Baseline and gap

[Yaker #5 at b64b7c7](https://github.com/juangcarmona/yaker/tree/b64b7c78aeaf868ea4b87c2a16414c796b27b6e0) reads one collection per authenticated consumer and granted domain. Its text and semantic paths rank passages from the active revision of every source in that collection. Source keys are only unique within a collection. The [DomusMind adapter from #425](https://github.com/juangcarmona/domusmind/blob/7186cabbf8b990df2768026eca48bac3ab8edcf9/docs/integrations/yaker-development.md) separates reader and writer credentials, pins the domain by configuration and sends only `query`, `mode` and `limit` to search. It exercises synthetic data in the development realm.

That contract fits manuals and other collections with a uniform audience. The Documents pilot also needs searches across different authorizations within one collection. Filtering a returned top-k lets an excluded exact match displace an eligible passage. The #5 server ignores unknown fields in the current request, so adding a filter to the same route would let older servers process that request with collection-wide scope.

## Candidate HTTP contract

`POST /v1/domains/{domain}/search/restricted` uses the ordinary bearer-token issuer, audience and client mapping. The operator marks a `(consumer, domain)` restricted in the grants file and gives the backend reader both `read` and `assert-source-scope` on that collection. The ordinary `/search` continues to serve uniform collections and denies even the authorized reader on a restricted collection. An older Yaker returns 404 for the new route. The client treats that response as unavailability and keeps queries on the restricted route.

DomusMind verifies the member, permission for the document and its source, and current revision. It sends its exact authorization decision on each request. Consumer comes from the authenticated client and domain from the granted route. Each pair is opaque, case-sensitive, and uses the same key and revision strings as publication.

```json
{
  "query": "menu-enero-07 martes lentejas",
  "mode": "text",
  "limit": 1,
  "sourceRevisions": [
    { "sourceKey": "menu/enero", "revision": "r2" }
  ]
}
```

| Condition | Response |
| --- | --- |
| Valid service token, collection grant, and allowed current revision | `200` with the usual `results` array |
| Invalid/missing token, or service outside the applicable grants | `401` or `403` before scope or content processing |
| Missing, null, malformed, ambiguous scope fields, or more than 256 pairs | `422 invalid_source_scope` |
| Explicit empty array and otherwise valid request | `200 {"results":[]}` without a database lookup or embedding request |
| Individually valid pairs that are stale, withdrawn, unknown, or only exist in another collection | No results attributable to those pairs |
| Entire serialized request over 64 KiB | `413 source_too_large` in the candidate server |
| Nonempty semantic request cannot use the active embedding profile | Existing semantic error, with explicit text search available to the caller |

The experiment counts supplied entries before collapsing duplicate pairs. The 64 KiB body budget and pair count are independent. Keys can occupy up to 512 UTF-8 bytes and revisions up to 128. Existing query and result limits still apply. The test values are candidates for the shared contract. A caller exceeding either budget reports the limit to its application. Splitting a scope across multiple requests needs a separate contract for comparable ranking and partial failures.

Yaker binds the pair arrays to PostgreSQL. Within the requested collection, the query materializes eligible revision IDs by matching each pair against the active ready revision of that source. Both text ranking and exact vector-distance ranking join to those IDs before sorting and applying the result limit. Text continues to use the current lexemes and identifier scores. Semantic search rechecks the active generation in the same read snapshot as candidate retrieval. The materialized relation covers eligibility, while PostgreSQL can choose which indexes and scans to use to produce the result. [PostgreSQL 17 CTE evaluation](https://www.postgresql.org/docs/17/queries-with.html#QUERIES-WITH-CTE-MATERIALIZATION)

A hit still contains `text`, `sourceKey`, `revision`, `reference`, `startLine` and `endLine`. Lines are one-based and inclusive in the text sent to Yaker. DomusMind supplies an opaque reference and resolves the source key, revision and line range against its own map for the exact published text. The fixture uses LF and a locator without page data. It revalidates the member's current rights and revision before showing excerpts or allowing downloads. DomusMind owns PDF bytes, their extraction, human ACLs and the independently authorized download. Yaker accepts UTF-8 text or Markdown and indexes the derived text.

## Qualification

The [Spanish fixture](../../../src/engine/tests/fixtures/restricted-search/menu.json), [grants](../../../src/engine/tests/fixtures/restricted-search/grants.toml) and [HTTP tests](../../../src/engine/tests/restricted_search.rs) run with PostgreSQL and pgvector, signed synthetic service tokens and a local deterministic embeddings endpoint. They exercise the same wire request as #425 on uniform collections and compare it with the restricted request. With `limit: 1`, both modes return the exact match in the uniform collection and the allowed passage in the restricted collection. A higher result limit still returns only the permitted current passage. Colliding keys and revisions occur in a second consumer and a second domain. Tests also cover replacement, withdrawal, restore with journal replay, empty/missing/malformed scope, body and count limits, reader and writer grants, and embedding outage.

Run against a disposable PostgreSQL server with pgvector and a role that can create isolated test databases. Supply its URL as `DATABASE_URL`.

```sh
cargo test --locked -- --include-ignored --skip measure_restricted_search_latency
cargo test --locked --release --test restricted_search measure_restricted_search_latency -- --ignored --nocapture
```

### Versioned HTTP evidence

[HTTP contract fixture v1](../../../src/engine/tests/fixtures/restricted-search/http-contract.v1.json) captures the candidate request and response for both modes, empty and invalid scopes, the ordinary route on a restricted collection and the dedicated route on #5. It records exact JSON and HTTP status. Send the fixture's `requestId` in `X-Request-Id` to make the error envelope reproducible. `repeatSourceRevision` expands the request's single pair to the stated number of entries. `padBodyToBytes` adds trailing ASCII spaces to the serialized JSON up to the stated size. These fields are fixture instructions. The request body contains only the expansion result.

The fixture follows the DomusMind candidate at local revision `dc174a89e04c6fd9ceed7cfe40759944376dab31` and its [handoff on #6](https://github.com/juangcarmona/yaker/issues/6#issuecomment-7923525245). Both use a dedicated route, exact revisions and a reference resolved by DomusMind. The wire tests also record these details for agreement.

- The candidate uses `source_too_large` for the HTTP 413 search error because the body reader is shared with publication. The fixture preserves that observed code while the teams agree on the error vocabulary.
- Yaker accepts a nullable `reference` and treats any supplied printable reference of up to 2,048 UTF-8 bytes as opaque. The exact publication digest includes a supplied reference. Changing only that value while reusing the revision returns `409 revision_reused`. A changed citation map also requires a new revision in DomusMind even when the Yaker payload would otherwise be identical. DomusMind presents evidence only when its own map resolves the returned pair and line range under current permission.
- The restricted endpoint enforces both the pair count and the byte size of the serialized request. At 65,536 bytes a valid empty scope succeeds, and at 65,537 it receives 413. With the .NET web serializer and the same short Spanish query, 256 UUID-based pairs used 31,830 bytes. With maximum-length identifiers, 256 ASCII pairs used 171,862 bytes and 97 fit. The Unicode case used 499,542 bytes for 256 pairs and 33 fit because the .NET serializer escaped those characters by default. The probe sends the largest request that fits each sample and checks HTTP 413 at the next pair when the byte limit binds. These are isolated samples. DomusMind should size its serialized request when applying the agreed limits.

The [Rust fixture runner](../../../src/engine/tests/fixtures/restricted-search/wire_contract.rs) exercises all 16 candidate cases and repeats the two allowed cases after journal replay. The [.NET probe](../../../src/engine/tests/fixtures/restricted-search/ContractProbe.cs) uses the DomusMind passage shape and the web JSON serializer to send requests to the same loopback service. It verifies the 16 candidate responses and the two 404 responses from the historical server. This evidence covers synthetic service tokens and embeddings. The actual DomusMind permissions, page map, in-flight revocation and target identity still require integration qualification.

Use a disposable PostgreSQL with pgvector and set `DATABASE_URL` first. The .NET probe needs SDK 10. Run from the Yaker worktree.

```bash
fixtures=src/engine/tests/fixtures/restricted-search
dotnet build "$fixtures/ContractProbe.cs" --output "$PWD/target/contract-dotnet" --nologo
export YAKER_CONTRACT_DOTNET="$PWD/target/contract-dotnet/ContractProbe.dll"
cargo test --locked --test restricted_search restricted_search_filters_before_top_one_and_survives_restore -- --ignored --nocapture

baseline=$(mktemp -d)
git archive b64b7c78aeaf868ea4b87c2a16414c796b27b6e0 Cargo.toml Cargo.lock src/engine |
  tar -xf - -C "$baseline"
tests="$baseline/src/engine/tests"
mkdir -p "$tests/fixtures/restricted-search"
cp "$fixtures/compatibility_on_main.rs" "$tests/compatibility_fixture.rs"
cp "$fixtures/http-contract.v1.json" "$fixtures/wire_contract.rs" "$tests/fixtures/restricted-search/"
cargo test --locked --manifest-path "$baseline/Cargo.toml" --test compatibility_fixture -- --nocapture
```

The [historical compatibility probe](../../../src/engine/tests/fixtures/restricted-search/compatibility_on_main.rs) also checks that #5 accepts the ordinary #425 request in both modes and treats the additional field on that route as unknown. The qualified restricted client uses the dedicated route for all requests.

### Latency

The [measured samples summary](../../../src/engine/tests/fixtures/restricted-search/benchmark.csv) reports end-to-end loopback HTTP p50 and p95. The test used a release Rust build, PostgreSQL 17.12 with pgvector 1.0.0, an Intel Core i9-10900X, four synthetic passages per active source, 1,024-dimensional synthetic vectors and the local embeddings stub. Each row used 10 warmups and 60 serial requests for up to five results. Uniform and restricted requests ran against the same indexed data. The SQL fixture stages rows directly and times retrieval only.

| Active sources | Asserted pairs | Text p95 (ms) | Semantic p95 (ms) |
| ---: | --- | ---: | ---: |
| 500 | Uniform | 26.335 | 24.739 |
| 500 | 1 | 1.158 | 5.475 |
| 500 | 16 | 2.391 | 8.937 |
| 500 | 64 | 5.448 | 17.579 |
| 500 | 256 | 16.125 | 69.510 |
| 5,000 | Uniform | 270.881 | 171.126 |
| 5,000 | 1 | 6.192 | 10.862 |
| 5,000 | 16 | 7.658 | 11.558 |
| 5,000 | 64 | 9.862 | 27.445 |
| 5,000 | 256 | 26.045 | 74.399 |

The 256-pair payload was about 11 KiB using short identifiers. At 500 sources, wide semantic scope costs more than uniform retrieval on the same passages. The runs measure little about live model cost or relevance in Spanish. The labelled pilot needs realistic query selectivity, passage lengths, realistic permission-set sizes, and cold and concurrent runs with the selected model and ingress.

## Isolated candidate on Bastion

The [local Documents pilot](../../integrations/domusmind-documents-pilot.md) uses a dedicated loopback listener, identity realm, database and journal. Its six labelled synthetic Spanish questions exercised the actual local BGE-M3 route and exact revision citations. The container challenge restored a database from before an invoice withdrawal, replayed the current journal and verified both modes with a surviving control. A second start of the restored copy with an unavailable embeddings route demonstrated independent text retrieval and an explicit semantic failure.

If the process has any restricted collections configured, it refuses to serve an existing database when the withdrawal journal is absent or contains an unreadable entry. A fresh database can initialize its journal. Uniform-only deployments keep their existing journal-reading behavior. The startup check cannot certify the completeness of a structurally valid journal. Operators still need to pair the backup with the current independent journal and confirm the environment and withdrawal evidence before reopening reads.

A candidate can support restricted search while using the former withdrawal behavior. When publication admission is unknown, the application requires `Yaker-Withdrawal-Semantics: revision-retirement-v1` on the exact DELETE response. Qualify this header end to end through the private route. [Withdrawal and replay contract](README.md#withdraw-while-work-is-pending)

## Promotion through infra.homelab

The synthetic environment from [infra.homelab #22](https://github.com/juangcarmona/infra.homelab/blob/7c7343c94e58ff4ebf79c225c96c8ad311bdcade/bastion/srv/services/yaker-dev/README.md) qualifies the development issuer and the legacy client flow. It uses Keycloak 26.8.3 on Bastion, the development realm, audience `yaker-dev`, identity claim `azp`, separate clients and domain `household-documents-dev`. A restricted pilot needs its own recorded deployment evidence.

1. Agree the route, request and error contract, citation resolution and scope limits with DomusMind. Complete the ProductShape approval and authorized apply, and review the ArcShape decision. Pin both application revisions and the Yaker image digest. Use a newly provisioned restricted collection and test the policy before publishing data.
2. Record client IDs, exact issuer, JWKS and CA trust, audience, identity claim, consumer, domain and grants for the target environment. Check expected service tokens and denial of a legacy token, wrong issuer/audience/client, writer, and ordinary reader. Restrict ingress to the backend network path and keep credentials in the deployment secret store. Use separate database and journal storage per environment, and verify environment identity before starting the service or replaying a journal.
3. Approve an embedding route and immutable profile for the data, with retention and egress rules. Inspect proxy, application, database and telemetry output for the absence of tokens, queries, excerpts and source scope. Disable shared caching of authorized responses. Measure cold and concurrent requests with the production passage and embedding profile before setting operational limits.
4. Back up the database, withdraw a revision and record the withdrawal after the backup, then restore into quarantine with the current independent journal. Verify replay before opening ingress and query the withdrawn pair explicitly in both modes alongside a surviving control. Exercise a human revocation in DomusMind and verify evidence and downloads are denied, including after restoration. If the journal is missing or incomplete, keep reads closed until independent reconciliation or a rebuild from the source of record. Agree erasure and backup retention before using household content.
