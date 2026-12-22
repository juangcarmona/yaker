//! Permanent source retirement against disposable PostgreSQL and a synthetic vector endpoint.

mod support;

use std::time::Duration;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::Connection;

use support::{Harness, Reply, Service};

const GRANTS: &str = include_str!("fixtures/restricted-search/grants.toml");
const CONTRACT: &str = include_str!("fixtures/source-retirement/http-contract.v1.json");
const HEADER: &str = "yaker-withdrawal-semantics";
const KEY: &str = "synthetic/menu";
const TEXT: &str = "El comedor sintético sirve arroz.";

async fn retire(service: &Service, client: &str, key: &str) -> Reply {
    service
        .request(
            Some(client),
            Method::PUT,
            &format!("/v1/domains/docs/retired-sources/{key}"),
            None,
        )
        .await
}

fn assert_retired(reply: Reply) {
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(reply.headers[HEADER], "source-retirement-v1");
}

fn assert_banned(reply: Reply) {
    assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.body);
    assert_eq!(reply.code(), "source_retired");
    assert_eq!(reply.body["error"]["retryable"], false);
}

async fn restricted_hits(service: &Service, mode: &str, revisions: &[&str]) -> Vec<String> {
    let source_revisions: Vec<_> = revisions
        .iter()
        .map(|revision| json!({"sourceKey": KEY, "revision": revision}))
        .chain([json!({"sourceKey": "surviving", "revision": "r1"})])
        .collect();
    let reply = service
        .request(
            Some("reader-a"),
            Method::POST,
            "/v1/domains/docs/search/restricted",
            Some(&json!({"query": "comedor arroz", "mode": mode, "sourceRevisions": source_revisions})),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    reply.body["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["sourceKey"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn permanent_wire_contract_before_first_publish_and_after_empty_restore() {
    let mut harness = Harness::new().await;
    std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
    let service = harness.start().await;
    service.stop().await;
    let backup = harness.backup().await;

    let service = harness.start().await;
    let fixture: Value = serde_json::from_str(CONTRACT).unwrap();
    let request = &fixture["retirement"];
    let path = request["path"].as_str().unwrap();
    let retirement = || Method::from_bytes(request["method"].as_str().unwrap().as_bytes()).unwrap();
    let denied = service
        .request(Some("reader-a"), retirement(), path, None)
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    assert!(!denied.headers.contains_key(HEADER));
    let wrong_domain = service
        .request(
            Some("writer-a"),
            retirement(),
            "/v1/domains/other/retired-sources/synthetic/menu",
            None,
        )
        .await;
    assert_eq!(wrong_domain.status, StatusCode::FORBIDDEN);

    for _ in 0..2 {
        let reply = service
            .request(Some("writer-a"), retirement(), path, None)
            .await;
        assert_eq!(
            u64::from(reply.status.as_u16()),
            request["status"].as_u64().unwrap()
        );
        assert_eq!(
            reply.headers[HEADER].to_str().unwrap(),
            request["headers"]["Yaker-Withdrawal-Semantics"]
        );
        assert!(reply.body.is_null());
    }
    let journal = harness.dir.join("withdrawals.jsonl");
    let bytes = std::fs::read(&journal).unwrap();
    assert_eq!(bytes.iter().filter(|byte| **byte == b'\n').count(), 1);
    assert!(
        !bytes
            .windows(TEXT.len())
            .any(|part| part == TEXT.as_bytes())
    );
    // Even the predecessor's permissive JSON-line reader first requires UTF-8.
    assert!(std::fs::read_to_string(&journal).is_err());

    let publication = &fixture["publicationAfterRetirement"];
    let banned = service
        .request(
            Some("writer-a"),
            Method::from_bytes(publication["method"].as_str().unwrap().as_bytes()).unwrap(),
            publication["path"].as_str().unwrap(),
            Some(&publication["body"]),
        )
        .await;
    assert_eq!(
        u64::from(banned.status.as_u16()),
        publication["status"].as_u64().unwrap()
    );
    assert_eq!(banned.body["error"]["code"], publication["error"]["code"]);
    assert_eq!(
        banned.body["error"]["retryable"],
        publication["error"]["retryable"]
    );
    assert_banned(
        service
            .publish("writer-a", KEY, "late-first", TEXT, None)
            .await,
    );

    let other_consumer = service
        .publish_and_settle("writer-b", KEY, "r1", TEXT, None)
        .await;
    assert_eq!(other_consumer["activeRevision"], "r1");
    let other_domain = service
        .request(
            Some("writer-a"),
            Method::PUT,
            "/v1/domains/archive/sources/synthetic/menu",
            Some(&publication["body"]),
        )
        .await;
    assert_eq!(other_domain.status, StatusCode::ACCEPTED);

    let prefix = service
        .publish_and_settle("writer-a", "synthetic/menu/new", "r1", TEXT, None)
        .await;
    assert_eq!(prefix["activeRevision"], "r1");

    let legacy = service
        .publish_and_settle("writer-a", "legacy", "r1", TEXT, None)
        .await;
    assert_eq!(legacy["activeRevision"], "r1");
    let mismatch = service.withdraw("writer-a", "legacy", "other").await;
    assert_eq!(mismatch.status, StatusCode::CONFLICT);
    assert_eq!(mismatch.code(), "revision_mismatch");
    let exact = service.withdraw("writer-a", "legacy", "r1").await;
    assert_eq!(exact.status, StatusCode::NO_CONTENT);
    assert_eq!(exact.headers[HEADER], "revision-retirement-v1");
    let reopened = service
        .publish_and_settle("writer-a", "legacy", "r2", TEXT, None)
        .await;
    assert_eq!(reopened["activeRevision"], "r2");
    service.stop().await;

    let saved = harness.dir.join("saved-journal");
    std::fs::rename(&journal, &saved).unwrap();
    std::fs::write(&journal, b"").unwrap();
    let err = harness
        .try_start()
        .await
        .err()
        .expect("an older journal cannot confirm a retirement found in PostgreSQL");
    assert!(format!("{err:#}").contains("missing a confirmed source retirement"));
    std::fs::rename(&saved, &journal).unwrap();

    // Recovery must insist on the journal even when the restored database has no sources.
    harness.use_database(&backup);
    harness.set("YAKER_REQUIRE_WITHDRAWAL_JOURNAL", "true");
    std::fs::rename(&journal, &saved).unwrap();
    let err = harness
        .try_start()
        .await
        .err()
        .expect("missing journal must prevent serving");
    assert!(format!("{err:#}").contains("cannot open the withdrawal journal"));
    std::fs::rename(&saved, &journal).unwrap();

    let service = harness.start().await;
    assert_banned(
        service
            .publish("writer-a", KEY, "late-first", TEXT, None)
            .await,
    );
    assert_banned(
        service
            .publish("writer-a", KEY, "new-after-restore", TEXT, None)
            .await,
    );
    assert_retired(retire(&service, "writer-a", KEY).await);
    let unrelated = service
        .publish_and_settle("writer-a", "synthetic/fresh", "r1", TEXT, None)
        .await;
    assert_eq!(unrelated["activeRevision"], "r1");
    service.stop().await;
    harness.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn pending_replacement_and_rebuild_do_not_resurrect_a_retired_source() {
    let mut harness = Harness::new().await;
    std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
    let service = harness.start().await;
    service
        .publish_and_settle("writer-a", KEY, "r1", TEXT, None)
        .await;
    service
        .publish_and_settle("writer-a", "surviving", "r1", TEXT, None)
        .await;
    let calls = harness.fake.calls();
    harness.fake.hold(true);

    let replacement = service
        .publish("writer-a", KEY, "r2", TEXT, Some("r1"))
        .await;
    assert_eq!(replacement.status, StatusCode::ACCEPTED);
    let operation = replacement.body["id"].as_str().unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while harness.fake.calls() == calls {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("replacement worker should reach the synthetic embedding request");

    assert_retired(retire(&service, "writer-a", KEY).await);
    harness.fake.hold(false);
    let operation = service.settle("writer-a", operation).await;
    assert_eq!(operation["state"], "failed");
    assert_eq!(operation["failure"]["code"], "withdrawn");
    for mode in ["text", "semantic"] {
        assert_eq!(
            restricted_hits(&service, mode, &["r1", "r2"]).await,
            ["surviving"]
        );
    }
    service.stop().await;

    harness.set("YAKER_EMBEDDINGS_PROFILE", "rebuild-64");
    let service = harness.start().await;
    let mut db = harness.db().await;
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            let ready: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM index_generations g JOIN scopes s ON s.id = g.scope_id
                 WHERE s.consumer = 'app-a' AND s.domain = 'docs'
                   AND g.profile = 'rebuild-64' AND g.state = 'active')",
            )
            .fetch_one(&mut db)
            .await
            .unwrap();
            if ready {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("the replacement index should be ready");
    db.close().await.unwrap();
    for mode in ["text", "semantic"] {
        assert_eq!(
            restricted_hits(&service, mode, &["r1", "r2"]).await,
            ["surviving"]
        );
    }
    assert_banned(service.publish("writer-a", KEY, "r3", TEXT, None).await);
    service.stop().await;
    harness.finish().await;
}

#[tokio::test]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn failed_confirmation_stays_fenced_and_replays_into_a_pre_retirement_backup() {
    let mut harness = Harness::new().await;
    let service = harness.start().await;
    service
        .publish_and_settle("writer-a", KEY, "r1", TEXT, None)
        .await;
    service
        .publish_and_settle("writer-a", "surviving", "r1", TEXT, None)
        .await;
    service.stop().await;
    let backup = harness.backup().await;

    let service = harness.start().await;
    let mut db = harness.db().await;
    sqlx::raw_sql(
        "CREATE FUNCTION fail_retirement_confirmation() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'fixture failure before confirmation commit'; END; $$;
         CREATE TRIGGER fail_retirement_confirmation BEFORE UPDATE OF retirement_confirmed ON sources
         FOR EACH ROW WHEN (NEW.retirement_confirmed IS TRUE)
         EXECUTE FUNCTION fail_retirement_confirmation()",
    )
    .execute(&mut db)
    .await
    .unwrap();
    db.close().await.unwrap();

    let failed = retire(&service, "writer-a", KEY).await;
    assert!(failed.status.is_server_error());
    assert!(!failed.headers.contains_key(HEADER));
    let journal = harness.dir.join("withdrawals.jsonl");
    let bytes = std::fs::read(&journal).unwrap();
    assert_eq!(bytes.iter().filter(|byte| **byte == b'\n').count(), 1);

    // Keep serving after the failure to exercise the already committed fence.
    assert_banned(service.publish("writer-a", KEY, "r2", TEXT, None).await);
    for mode in ["text", "semantic"] {
        assert_eq!(
            service.hits("reader-a", "comedor arroz", mode).await,
            [("surviving".into(), "r1".into())]
        );
    }
    service.stop().await;

    harness.use_database(&backup);
    let service = harness.start().await;
    assert_retired(retire(&service, "writer-a", KEY).await);
    assert_eq!(std::fs::read(&journal).unwrap(), bytes);
    for revision in ["r1", "r2"] {
        assert_banned(service.publish("writer-a", KEY, revision, TEXT, None).await);
    }
    for mode in ["text", "semantic"] {
        assert_eq!(
            service.hits("reader-a", "comedor arroz", mode).await,
            [("surviving".into(), "r1".into())]
        );
    }
    service.stop().await;
    harness.finish().await;
}

#[tokio::test]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn purge_preserves_retirement_fences_before_and_after_restore() {
    const EXACT_KEY: &str = "synthetic/exact-withdrawal";
    const REVISION: &str = "r1";

    async fn assert_fences(service: &Service) {
        assert_banned(service.publish("writer-a", KEY, "fresh", TEXT, None).await);
        let exact = service
            .publish("writer-a", EXACT_KEY, REVISION, TEXT, None)
            .await;
        assert_eq!(exact.status, StatusCode::CONFLICT);
        assert_eq!(exact.code(), "revision_reused");
        for mode in ["text", "semantic"] {
            let restricted = service
                .request(
                    Some("reader-a"),
                    Method::POST,
                    "/v1/domains/docs/search/restricted",
                    Some(&json!({
                        "query": "comedor arroz",
                        "mode": mode,
                        "sourceRevisions": [
                            {"sourceKey": KEY, "revision": REVISION},
                            {"sourceKey": EXACT_KEY, "revision": REVISION}
                        ]
                    })),
                )
                .await;
            assert_eq!(restricted.status, StatusCode::OK, "{}", restricted.body);
            assert_eq!(restricted.body["results"], json!([]));
            assert_eq!(
                service.hits("writer-b", "comedor arroz", mode).await,
                [(KEY.into(), REVISION.into())]
            );
        }
    }

    async fn derivatives(
        db: &mut sqlx::PgConnection,
        consumer: &str,
        key: &str,
    ) -> (bool, bool, bool, bool, bool) {
        sqlx::query_as(
            "SELECT r.content IS NOT NULL, r.reference IS NOT NULL, r.erased_at IS NOT NULL,
                    EXISTS (SELECT 1 FROM passages p WHERE p.revision_id = r.id),
                    EXISTS (SELECT 1 FROM passage_vectors v JOIN passages p ON p.id = v.passage_id
                            WHERE p.revision_id = r.id)
             FROM revisions r JOIN sources s ON s.id = r.source_id
             JOIN scopes sc ON sc.id = s.scope_id
             WHERE sc.consumer = $1 AND sc.domain = 'docs' AND s.source_key = $2 AND r.revision = $3",
        )
        .bind(consumer)
        .bind(key)
        .bind(REVISION)
        .fetch_one(db)
        .await
        .unwrap()
    }

    let mut harness = Harness::new().await;
    std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
    harness.set("YAKER_ERASURE_PERIOD", "1h");
    harness.set("YAKER_PURGE_INTERVAL", "100ms");
    let service = harness.start().await;
    for (client, key) in [
        ("writer-a", KEY),
        ("writer-a", EXACT_KEY),
        ("writer-b", KEY),
    ] {
        let operation = service
            .publish_and_settle(client, key, REVISION, TEXT, None)
            .await;
        assert_eq!(operation["state"], "ready");
    }
    service.stop().await;
    let backup = harness.backup().await;

    let journal = harness.dir.join("withdrawals.jsonl");
    let mut current_journal = Vec::new();
    let present = (true, true, false, true, true);
    let erased = (false, false, true, false, false);
    for restoring in [false, true] {
        if restoring {
            harness.use_database(&backup);
        }
        let service = harness.start().await;
        if !restoring {
            assert_retired(retire(&service, "writer-a", KEY).await);
            let exact = service.withdraw("writer-a", EXACT_KEY, REVISION).await;
            assert_eq!(exact.status, StatusCode::NO_CONTENT, "{}", exact.body);
            assert_eq!(exact.headers[HEADER], "revision-retirement-v1");
            current_journal = std::fs::read(&journal).unwrap();
            assert!(!current_journal.is_empty());
        }

        // On restore these are the first HTTP checks, before any purge or new withdrawal.
        assert_fences(&service).await;
        let mut db = harness.db().await;
        for key in [KEY, EXACT_KEY] {
            assert_eq!(derivatives(&mut db, "app-a", key).await, present);
        }
        assert_eq!(derivatives(&mut db, "app-b", KEY).await, present);

        // Age only the two retired fixture rows in this disposable database.
        // The configured worker, rather than a test SQL delete, must erase both.
        let aged = sqlx::query(
            "UPDATE revisions r SET hidden_at = now() - interval '2 hours'
             FROM sources s JOIN scopes sc ON sc.id = s.scope_id
             WHERE r.source_id = s.id AND sc.consumer = 'app-a' AND sc.domain = 'docs'
               AND s.source_key IN ($1, $2) AND r.revision = $3 AND r.state = 'withdrawn'",
        )
        .bind(KEY)
        .bind(EXACT_KEY)
        .bind(REVISION)
        .execute(&mut db)
        .await
        .unwrap();
        assert_eq!(aged.rows_affected(), 2);

        tokio::time::timeout(Duration::from_secs(8), async {
            while derivatives(&mut db, "app-a", KEY).await != erased
                || derivatives(&mut db, "app-a", EXACT_KEY).await != erased
            {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!("configured purge did not erase both rows (restore={restoring})")
        });
        assert_eq!(derivatives(&mut db, "app-b", KEY).await, present);
        db.close().await.unwrap();

        assert_fences(&service).await;
        assert_eq!(std::fs::read(&journal).unwrap(), current_journal);
        service.stop().await;
    }
    harness.finish().await;
}

#[cfg(target_os = "linux")]
#[tokio::test]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn journal_io_failure_never_confirms_a_pending_database_fence() {
    use std::{path::Path, sync::Arc};

    use axum::{body::Body, http::Request};
    use tokio::sync::Notify;
    use tower::ServiceExt;
    use yaker::{
        Engine,
        auth::{Authenticator, Grants, Keys},
        embeddings::Embedder,
        journal::Journal,
        store::{ProfileSpec, Store},
    };

    let mut harness = Harness::new().await;
    let service = harness.start().await;
    let cases = [(KEY, "/dev/full"), ("synthetic/other-menu", "/dev/null")];
    for (key, _) in cases {
        service
            .publish_and_settle("writer-a", key, "r1", TEXT, None)
            .await;
    }
    service
        .publish_and_settle("writer-a", "surviving", "r1", TEXT, None)
        .await;
    service.stop().await;
    let backup = harness.backup().await;

    let service = harness.start().await;
    let journal_path = harness.dir.join("withdrawals.jsonl");
    // /dev/full fails the append. /dev/null accepts it and fails fdatasync.
    for (key, device) in cases {
        // Recreate the failed writer as well as retrying on the same writer.
        // Neither the in-memory error nor a restart can turn "pending" into a receipt.
        for _ in 0..2 {
            let config = harness.config();
            let keys = Keys::load(config.auth.keys.clone()).await.unwrap();
            let grants = Grants::load(&config.auth.grants_file).unwrap();
            let app = yaker::api::router(Arc::new(Engine {
                store: Store::from_pool(service.running.engine.store.pool().clone()),
                auth: Authenticator::new(&config.auth, keys, grants),
                embedder: Embedder::new(config.embeddings.clone()).unwrap(),
                profile: ProfileSpec::from_config(&config.embeddings),
                journal: Journal::open(Path::new(device), false).await.unwrap(),
                work: Notify::new(),
                config,
            }));
            for _ in 0..2 {
                let response = app
                    .clone()
                    .oneshot(
                        Request::builder()
                            .method(Method::PUT)
                            .uri(format!("/v1/domains/docs/retired-sources/{key}"))
                            .header(
                                "authorization",
                                format!("Bearer {}", harness.signer.token("writer-a")),
                            )
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert!(response.status().is_server_error());
                assert!(!response.headers().contains_key(HEADER));
                let pending: Option<bool> = sqlx::query_scalar(
                    "SELECT retirement_confirmed FROM sources WHERE source_key = $1",
                )
                .bind(key)
                .fetch_one(service.running.engine.store.pool())
                .await
                .unwrap();
                assert_eq!(pending, Some(false));
                assert_banned(service.publish("writer-a", key, "next", TEXT, None).await);
            }
        }
    }
    assert!(std::fs::read(&journal_path).unwrap().is_empty());
    let expect_surviving = [("surviving".into(), "r1".into())];
    for mode in ["text", "semantic"] {
        assert_eq!(
            service.hits("reader-a", "comedor arroz", mode).await,
            expect_surviving
        );
    }
    service.stop().await;

    // Restart at the DB-first boundary with no durable permanent record.
    let service = harness.start().await;
    assert!(std::fs::read(&journal_path).unwrap().is_empty());
    for (key, _) in cases {
        assert_banned(service.publish("writer-a", key, "next", TEXT, None).await);
    }
    for mode in ["text", "semantic"] {
        assert_eq!(
            service.hits("reader-a", "comedor arroz", mode).await,
            expect_surviving
        );
    }

    for (index, (key, _)) in cases.into_iter().enumerate() {
        assert_retired(retire(&service, "writer-a", key).await);
        assert_retired(retire(&service, "writer-a", key).await);
        let bytes = std::fs::read(&journal_path).unwrap();
        assert_eq!(
            bytes.iter().filter(|byte| **byte == b'\n').count(),
            index + 1
        );
    }
    service.stop().await;

    harness.use_database(&backup);
    let service = harness.start().await;
    for (key, _) in cases {
        for revision in ["r1", "next"] {
            assert_banned(service.publish("writer-a", key, revision, TEXT, None).await);
        }
    }
    for mode in ["text", "semantic"] {
        assert_eq!(
            service.hits("reader-a", "comedor arroz", mode).await,
            expect_surviving
        );
    }
    service.stop().await;
    harness.finish().await;
}

#[tokio::test]
#[ignore = "requires disposable PostgreSQL and YAKER_PREDECESSOR_BINARY built at a1a46d2"]
async fn predecessor_refuses_permanent_journal_in_both_modes() {
    use std::{fs::File, net::TcpListener, process::Command};

    let predecessor = std::env::var("YAKER_PREDECESSOR_BINARY")
        .expect("build a1a46d2 and set YAKER_PREDECESSOR_BINARY");
    let writer = Harness::new().await;
    let service = writer.start().await;
    assert_retired(retire(&service, "writer-a", KEY).await);
    service.stop().await;
    let journal = writer.dir.join("withdrawals.jsonl");

    for restricted in [false, true] {
        let mut reader = Harness::new().await;
        if restricted {
            std::fs::write(reader.dir.join("grants.toml"), GRANTS).unwrap();
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        reader.set("YAKER_BIND", &address.to_string());

        let log = reader.dir.join("predecessor.log");
        let file = File::create(&log).unwrap();
        let mut old = Command::new(&predecessor)
            .env_clear()
            .envs(&reader.vars)
            .stdout(file.try_clone().unwrap())
            .stderr(file)
            .spawn()
            .unwrap();

        // Start on a fresh database and legacy journal to verify HTTP behavior.
        let http = reqwest::Client::new();
        let base = format!("http://{address}");
        let ready = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                if old.try_wait().unwrap().is_some() {
                    return false;
                }
                if http
                    .get(format!("{base}/health/ready"))
                    .send()
                    .await
                    .is_ok_and(|response| response.status().is_success())
                {
                    return true;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await;
        if !matches!(ready, Ok(true)) {
            let _ = old.kill();
            let _ = old.wait();
            panic!(
                "predecessor did not start: {}",
                std::fs::read_to_string(&log).unwrap()
            );
        }
        let fixture: Value = serde_json::from_str(CONTRACT).unwrap();
        let missing = http
            .put(format!(
                "{base}{}",
                fixture["retirement"]["path"].as_str().unwrap()
            ))
            .bearer_auth(reader.signer.token("writer-a"))
            .send()
            .await;
        old.kill().unwrap();
        old.wait().unwrap();
        let missing = missing.unwrap();
        assert_eq!(
            missing.status().as_u16() as u64,
            fixture["olderServer"]["status"]
        );
        let error: Value = missing.json().await.unwrap();
        assert_eq!(
            error["error"]["code"],
            fixture["olderServer"]["error"]["code"]
        );

        reader.set("YAKER_WITHDRAWAL_JOURNAL", journal.to_str().unwrap());
        let file = File::create(&log).unwrap();
        let mut old = Command::new(&predecessor)
            .env_clear()
            .envs(&reader.vars)
            .stdout(file.try_clone().unwrap())
            .stderr(file)
            .spawn()
            .unwrap();
        let exited = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                if let Some(status) = old.try_wait().unwrap() {
                    break status;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await;
        if exited.is_err() {
            old.kill().unwrap();
            old.wait().unwrap();
        }
        assert!(
            !exited
                .expect("predecessor must refuse the journal")
                .success()
        );
        let output = std::fs::read_to_string(&log).unwrap();
        assert!(output.contains("valid UTF-8"), "{output}");
        assert!(!output.contains("YAKER is listening"), "{output}");
        reader.finish().await;
    }
    writer.finish().await;
}
