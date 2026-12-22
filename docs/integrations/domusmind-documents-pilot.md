# DomusMind Documents pilot on Bastion

This local candidate is for synthetic content and machine identities. The [ProductShape change](../product/changes/active/chg-restricted-source-search/change.md) is in draft and [ADR-0003](../architecture/09-architecture-decisions/ADR-0003-filter-authorized-revisions-before-ranking.md) is proposed. The [HTTP contract v1](../../src/engine/tests/fixtures/restricted-search/http-contract.v1.json) describes the candidate wire behavior.

## Isolation and identity

Run this project on the Bastion Linux host with Docker, Compose, BuildKit and access to the existing BGE-M3 development route at `127.0.0.1:12417`. It uses one indexing worker and batches of at most two passages. Everything else belongs to the `yaker-documents-pilot` Compose project.

| Surface | Connection |
| --- | --- |
| Yaker API | `http://127.0.0.1:8083/` on Bastion |
| Identity issuer | `http://127.0.0.1:18084/realms/yaker-documents-pilot` |
| Identity audience and client claim | `yaker-documents-pilot`, `azp` |
| Consumer and restricted domain | `domusmind`, `household-documents-pilot` |
| Machine clients | `documents-publisher` has `write`. `documents-reader` has `read` and `assert-source-scope`. |
| PostgreSQL and journal | PostgreSQL on loopback port 55433. Named volumes `yaker-documents-pilot_postgres` and `yaker-documents-pilot_journal` are separate. |

The backend reads `domusmind.env` from the generated owner-only runtime directory. The private file supplies `Yaker__BaseUrl`, `Yaker__TokenEndpoint`, `Yaker__Domain` and both service credentials. The caller needs the restricted search operation from the candidate contract. A co-located process can use the loopback URLs directly. A backend on another host needs a trusted tunnel with both ports forwarded or a private route agreed in infra.homelab.

## Build and initialize a disposable pilot

For the existing Bastion pilot, use the [durable startup](#persistent-local-operations) with its seeded identity volume. The base-only startup below is for initial provisioning on a host where the pilot listeners are free.

Use a worktree containing the pilot. The command builds from the exact runtime revision using the Cargo lockfile and pinned base images. The Dockerfile can still build with its default bases for other environments.

```bash
candidate=21defc17fdfa3d686f31aafbaa9d18913888871a
export YAKER_PILOT_IMAGE=yaker:documents-pilot-21defc17fdfa
git archive "$candidate" |
docker build --platform linux/amd64 --file infra/Dockerfile --tag "$YAKER_PILOT_IMAGE" \
  --label "org.opencontainers.image.revision=$candidate" \
  --build-arg RUST_IMAGE=rust@sha256:47145dcd375f5f2a29b245a79009b5a341c6001cf42e9bff5f5e5ab9f4abf16a \
  --build-arg RUNTIME_IMAGE=gcr.io/distroless/cc-debian12@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f \
  --build-arg SOURCE_DATE_EPOCH="$(git show -s --format=%ct "$candidate")" -

runtime="$HOME/.local/share/yaker-documents-pilot"
python3 -B infra/documents-pilot/prepare.py "$runtime"
docker compose --env-file "$runtime/compose.env" -f infra/documents-pilot/compose.yaml up -d
curl -fsS http://127.0.0.1:8083/health/ready
curl -fsS http://127.0.0.1:18084/realms/yaker-documents-pilot/.well-known/openid-configuration
```

Preparation uses the Keycloak container import user's UID 1000 and retains the generated service credentials when rerun. Keep the two volumes together with the identity of this environment. Stop just this project with `docker compose --env-file "$runtime/compose.env" -f infra/documents-pilot/compose.yaml stop`. Retain the current independent journal when testing an older database backup.

## Persistent local operations

The durable profile keeps the same candidate images, configuration, client credentials and loopback addresses. Use the base Compose file with [the durable overlay](../../infra/documents-pilot/compose.durable.yaml) in the same project. All three services use `unless-stopped`. Compose waits for working PostgreSQL and Keycloak health checks before starting Yaker. Docker's restart policy handles process exits and intentionally stopped containers stay stopped. A health status alone does not restart a process, and the Compose dependency order applies to Compose starts. [Docker restart policies](https://docs.docker.com/engine/containers/start-containers-automatically/) · [Compose startup order](https://docs.docker.com/compose/how-tos/startup-order/)

- PostgreSQL health uses an authenticated local `SELECT 1`.
- Keycloak health requires the exact realm issuer and token endpoint in OIDC discovery and a nonempty JWKS response. Client authentication is checked separately during qualification.
- Yaker health requires HTTP 200 from `/health/ready` and the ready status backed by a database query. The [health check](../../infra/documents-pilot/healthcheck.sh) makes no model request. The synthetic semantic smoke checks the actual local BGE-M3 path.

Keycloak mounts the external `yaker-documents-pilot_identity` volume at `/opt/keycloak/data/h2`. H2 remains the pinned development database for this synthetic, single-instance realm. The active containers own their respective H2, PostgreSQL and journal volumes. A copy helper may write a new offline volume before its first start. [Keycloak database configuration](https://www.keycloak.org/server/db)

### Prepare the overlay and take a recovery point

Set `runtime` and `YAKER_PILOT_IMAGE` as above. Install the pinned static BusyBox probe without changing the engine or Keycloak images.

```bash
umask 077
mkdir -p "$runtime/health"
busybox_image=busybox@sha256:7aa3d3c53cc1ed823c6a5967ebaac87700a5b0766af45ff599dbca3506c8b072
docker pull "$busybox_image"
probe=$(docker create --network none "$busybox_image" true)
docker cp "$probe:/bin/busybox" "$runtime/health/busybox"
docker rm "$probe"
chmod 0755 "$runtime/health/busybox"
base=(docker compose --env-file "$runtime/compose.env" -f infra/documents-pilot/compose.yaml)
durable=("${base[@]}" -f infra/documents-pilot/compose.durable.yaml)
"${durable[@]}" config --quiet
```

For the first cutover, announce downtime and stop Yaker before taking the database and journal checkpoint. Stop Keycloak before copying its H2 database. The commands below assume the verified existing `yaker-documents-pilot` project and a private owner-only runtime directory. Preserve that checkpoint as a unit.

```bash
backup=$(mktemp -d "$runtime/pre-durable.XXXXXXXX")
"${base[@]}" stop -t 35 yaker
"${base[@]}" stop -t 30 identity
docker exec yaker-documents-pilot-postgres-1 pg_dump -U yaker -Fc yaker > "$backup/postgres.dump"
docker exec -i yaker-documents-pilot-postgres-1 pg_restore --list < "$backup/postgres.dump" >/dev/null
docker cp yaker-documents-pilot-yaker-1:/var/lib/yaker/withdrawals.jsonl "$backup/withdrawals.jsonl"
docker cp yaker-documents-pilot-identity-1:/opt/keycloak/data/h2/keycloakdb.mv.db "$backup/keycloakdb.mv.db"
cp "$runtime/realm.json" "$runtime/compose.env" "$runtime/domusmind.env" "$backup/"
chmod 0600 "$backup"/*
```

Provision `yaker-documents-pilot_identity` once. The seed command requires an empty volume with no existing container attached. It copies H2 from the stopped realm and compares the resulting bytes before any Keycloak start. Keep the existing PostgreSQL and journal volumes attached to the same Compose project.

```bash
identity_volume=yaker-documents-pilot_identity
docker volume create --label purpose=synthetic-yaker-documents-pilot "$identity_volume"
test -z "$(docker ps -aq --filter "volume=$identity_volume")"
pg_image=$(docker inspect yaker-documents-pilot-postgres-1 --format '{{.Image}}')
docker run --rm --network none   --mount "type=volume,source=$identity_volume,target=/h2"   --mount "type=bind,source=$backup,target=/backup,readonly"   --entrypoint sh "$pg_image" -ec '
    test -z "$(ls -A /h2)"
    chown 1000:0 /h2
    chmod 0700 /h2
    install -o 1000 -g 0 -m 0600 /backup/keycloakdb.mv.db /h2/keycloakdb.mv.db
    cmp -s /backup/keycloakdb.mv.db /h2/keycloakdb.mv.db
  '
"${durable[@]}" up -d --force-recreate --wait --wait-timeout 120
```

For later starts, use `"${durable[@]}" up -d --wait`. Stop with `"${durable[@]}" stop` to retain all volumes and pause restart policy. To revert only automatic restart, apply `docker update --restart=no` to the three verified project containers. To revert the entire overlay, use the base configuration with a mount-only override for the same external `yaker-documents-pilot_identity` volume at `/opt/keycloak/data/h2` and recreate in order. Dropping that mount would start a fresh H2 store.

Recover an older PostgreSQL dump into a quarantined copy with the *current* independent Yaker journal. Reuse the cold H2 seed procedure on a separate empty volume to recover the pinned Keycloak identity. The private backup includes the realm seed and unchanged client setup. A reset using only the seed can recreate clients and credentials but would create new realm state, including signing key identifiers. Keep recovery points and service credentials private.

For verification across a maintenance window, run [the durability smoke](../../infra/documents-pilot/verify-durable.py) with `seed --env "$runtime/domusmind.env" --control <private-path>` before stopping, then `verify --env "$runtime/domusmind.env" --control <private-path> --receipt <receipt-path>` after recreating. Run with `python3 -B`. It obtains fresh reader and writer tokens, compares the realm's public key IDs, verifies both search modes on the existing revision, checks a preexisting retirement, then retires the searchable control and verifies its absence and late-publication denial.

On 22 December 2026 the team stopped the API at 01:22 UTC, took the private recovery point, recreated all three services, and restarted Yaker once more. By 01:23:20 UTC, all three health checks passed with the prior Yaker image digest. The smoke acquired fresh tokens with the existing clients, confirmed the realm's key identifiers, found the revision it had seeded before shutdown in both modes, and verified the explicit retirement receipt and late-publication rejection. The Docker daemon remained running throughout the intervention.

## Run qualification

```bash
runtime="$HOME/.local/share/yaker-documents-pilot"
mkdir -p target
python3 -B infra/documents-pilot/qualify.py --env "$runtime/domusmind.env" \
  --output target/documents-pilot-relevance.json
python3 -B infra/documents-pilot/challenge-recovery.py --env "$runtime/domusmind.env" \
  --receipt target/documents-pilot-relevance.json
```

Each qualification creates fresh synthetic keys and leaves the surviving lease and invoice available as recovery controls. The recovery command withdraws the invoice identified in that receipt, restores a pre-withdrawal database into a disposable container, and copies in the current journal. The restored image on loopback port 8084 uses the same service identity in the pilot realm. It verifies that repeated DELETE confirms exact retirement with `Yaker-Withdrawal-Semantics: revision-retirement-v1` and that a delayed publication receives `409 revision_reused` before and after restoring a backup that predates the withdrawal. It also exercises both search modes with a surviving lease and the withdrawn invoice. Then it restarts only the restored copy with an unavailable embeddings URL. Text and an empty scope still succeed, while nonempty semantic search returns `503 embeddings_unavailable`. The command removes the restored database, journal copy and temporary service when complete.

The 21 December 2026 run used the local BGE-M3 Q8 route with 1,024 dimensions, PostgreSQL 17.12 and pgvector 1.0.0. It verified parallel publication retries, service grants, line-to-page citations, revision replacement and idempotent withdrawal. The largest publication had 1,711 UTF-8 bytes and yielded two separately cited lease passages using the 1,200-byte split. The labelled evidence was within the first three results for all six questions in each mode.

| Question | Text rank | Semantic rank |
| --- | ---: | ---: |
| Tuesday first course | 1 | 1 |
| Tuesday fish-free alternative | 1 | 1 |
| Monthly rent | 1 | 1 |
| Lease notice period | 1 | 1 |
| Invoice total | 1 | 1 |
| Invoice due date | 3 | 1 |

The relevance trial used real embeddings on synthetic text. The labelled sample, a local network hop and one serial run are insufficient to establish a production relevance threshold or latency budget.

## Consumer behavior

Publish UTF-8 text or Markdown and a revision that identifies the exact extracted text and citation map. DomusMind owns the original PDF and maps returned lines to its own pages. It rechecks current member authorization before presenting evidence or serving the file. A search transport failure leaves local metadata, titles and downloads available through DomusMind.

For unknown publication admission, DomusMind retries the exact `DELETE` and leaves `withdrawing` only after a `204` with `Yaker-Withdrawal-Semantics: revision-retirement-v1`. The usual withdrawal call may still handle known admission as before. If the header is absent or unrecognized, keep the revision excluded and explain the need to update or reconcile. An older server may support restricted search and still return a bare `204`. Proxy routes must preserve the confirmation header. A `409 revision_mismatch` on DELETE still means a different live revision requires reconciliation. A valid delayed `PUT` for the confirmed pair receives `409 revision_reused`. A later enrollment needs a fresh publication revision. [Withdrawal and replay contract](../architecture/06-runtime-view/README.md#withdraw-while-work-is-pending)

The [predecessor probe](../../src/engine/tests/fixtures/restricted-search/withdrawal_on_predecessor.rs) tests the unsafe compatibility assumption directly. Copy it to `src/engine/tests/withdrawal_on_predecessor.rs` in an isolated checkout of `c52b00e7e400a2d4f08c8311b4369226b41ebe0a`. Run `cargo test --locked --test withdrawal_on_predecessor` with a disposable PostgreSQL/pgvector `DATABASE_URL`. Restricted search responds and the matching DELETE returns `204` without the new header.

The local challenge did not exercise a member revocation in the DomusMind interface, a real PDF extraction or a deployment in the household environment. Those checks, identity pinning, the operational limits and the restore gate belong to the coordinated pilot review. [Runtime design and promotion conditions](../architecture/06-runtime-view/restricted-source-search.md)
