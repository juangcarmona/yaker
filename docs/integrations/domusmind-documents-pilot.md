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

## Build and start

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
