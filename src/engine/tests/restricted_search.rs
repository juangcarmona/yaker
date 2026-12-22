//! Candidate contract qualification against an isolated PostgreSQL with pgvector.

mod support;
#[path = "fixtures/restricted-search/wire_contract.rs"]
mod wire_contract;

use std::time::{Duration, Instant};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::Connection;

use support::{Harness, Mode, Reply, Service};

const GRANTS: &str = include_str!("fixtures/restricted-search/grants.toml");
const FIXTURE: &str = include_str!("fixtures/restricted-search/menu.json");
const RESTRICTED_PATH: &str = "/v1/domains/docs/search/restricted";

async fn publish_fixture(
    service: &Service,
    client: &str,
    domain: &str,
    document: &Value,
    expected: Option<&str>,
) {
    let source_key = document["sourceKey"].as_str().unwrap();
    let reply = service
        .request(
            Some(client),
            Method::PUT,
            &format!("/v1/domains/{domain}/sources/{source_key}"),
            Some(&publication(document, expected)),
        )
        .await;
    assert_eq!(reply.status, StatusCode::ACCEPTED, "{}", reply.body);
    let id = reply.body["id"].as_str().unwrap();
    let path = format!("/v1/domains/{domain}/operations/{id}");
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let reply = service
            .request(Some(client), Method::GET, &path, None)
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        match reply.body["state"].as_str() {
            Some("ready") => return,
            Some("pending") if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            _ => panic!("operation did not become ready: {}", reply.body),
        }
    }
}

fn publication(document: &Value, expected: Option<&str>) -> Value {
    json!({
        "revision": document["revision"],
        "text": document["text"],
        "reference": document["reference"],
        "expectedRevision": expected,
        "mediaType": "text/plain"
    })
}

fn pair(document: &Value) -> Value {
    json!({ "sourceKey": document["sourceKey"], "revision": document["revision"] })
}

async fn restricted_search(service: &Service, body: &Value) -> Reply {
    service
        .request(Some("reader-a"), Method::POST, RESTRICTED_PATH, Some(body))
        .await
}

fn assert_retirement_receipt(reply: Reply) {
    assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.body);
    assert_eq!(
        reply.headers["yaker-withdrawal-semantics"],
        "revision-retirement-v1"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn document_readiness_requires_a_successful_embedding_batch() {
    let mut harness = Harness::new().await;
    std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
    harness.set("YAKER_SPLIT_TEXT_PLAIN_SIZE", "300");
    harness.set("YAKER_SPLIT_TEXT_PLAIN_OVERLAP", "0");
    harness.set("YAKER_EMBEDDINGS_BATCH_SIZE", "4");
    harness.fake.set_max_request_words(128);
    let service = harness.start().await;
    harness.fake.hold(true);

    let text = include_str!("fixtures/document-readiness/synthetic-menu.txt");
    let mut publication = json!({
        "revision": "batch-rejected", "mediaType": "text/plain", "text": text,
        "reference": "fixture:synthetic-menu", "expectedRevision": null,
    });
    let request = json!({
        "query": "merluza", "mode": "text", "limit": 1,
        "sourceRevisions": [{"sourceKey": "menu", "revision": "batch-rejected"}],
    });
    let admission = service
        .put_json(Some("writer-a"), "menu", &publication)
        .await;
    assert_eq!(admission.status, StatusCode::ACCEPTED, "{}", admission.body);
    let id = admission.body["id"].as_str().unwrap();
    let pending = service.operation("writer-a", id).await;
    assert_eq!(pending.status, StatusCode::OK, "{}", pending.body);
    assert_eq!(pending.body["state"], "pending");
    assert!(pending.body["activeRevision"].is_null());
    let result = restricted_search(&service, &request).await;
    assert_eq!(result.status, StatusCode::OK, "{}", result.body);
    assert_eq!(result.body["results"], json!([]));

    harness.fake.hold(false);
    let failed = service.settle("writer-a", id).await;
    assert_eq!(failed["state"], "failed", "{failed}");
    assert_eq!(failed["sourceKey"], "menu");
    assert_eq!(failed["revision"], "batch-rejected");
    assert_eq!(
        failed["failure"],
        json!({"code": "embedding_input_rejected", "retryable": false})
    );
    assert!(failed["activeRevision"].is_null());
    let replay = service
        .put_json(Some("writer-a"), "menu", &publication)
        .await;
    assert_eq!(replay.status, StatusCode::OK, "{}", replay.body);
    assert_eq!(replay.body, failed);
    service.stop().await;

    // Keep text, splitter and profile fixed. Each two-passage request fits the fake budget.
    harness.set("YAKER_EMBEDDINGS_BATCH_SIZE", "2");
    let service = harness.start().await;
    publication["revision"] = json!("batch-accepted");
    let corrected = service
        .put_json(Some("writer-a"), "menu", &publication)
        .await;
    assert_eq!(corrected.status, StatusCode::ACCEPTED, "{}", corrected.body);
    let ready = service
        .settle("writer-a", corrected.body["id"].as_str().unwrap())
        .await;
    assert_eq!(ready["state"], "ready", "{ready}");
    assert_eq!(ready["activeRevision"], "batch-accepted");
    assert!(ready["failure"].is_null());

    let general_menu = text.lines().nth(1).unwrap();
    let mut request = request;
    for (mode, query) in [
        ("text", "merluza"),
        ("semantic", "merluza al horno con patatas"),
    ] {
        request["mode"] = json!(mode);
        request["query"] = json!(query);
        request["sourceRevisions"][0]["revision"] = json!("batch-rejected");
        let failed_scope = restricted_search(&service, &request).await;
        assert_eq!(failed_scope.status, StatusCode::OK, "{}", failed_scope.body);
        assert_eq!(failed_scope.body["results"], json!([]));

        request["sourceRevisions"][0]["revision"] = json!("batch-accepted");
        let ready_scope = restricted_search(&service, &request).await;
        assert_eq!(ready_scope.status, StatusCode::OK, "{}", ready_scope.body);
        assert_eq!(
            ready_scope.body["results"],
            json!([{
                "sourceKey": "menu", "revision": "batch-accepted",
                "reference": "fixture:synthetic-menu", "text": general_menu,
                "startLine": 2, "endLine": 2,
            }])
        );
    }
    service.stop().await;
    harness.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn restricted_search_filters_before_top_one_and_survives_restore() {
    let mut harness = Harness::new().await;
    let grants = harness.dir.join("grants.toml");
    let uniform_grants = std::fs::read_to_string(&grants).unwrap();
    let uniform_grants = uniform_grants.replacen(
        "[[clients]]\nid = \"reader-a\"",
        "[[clients.grants]]\ndomain = \"archive\"\nactions = [\"read\", \"write\"]\n\n[[clients]]\nid = \"reader-a\"",
        1,
    );
    std::fs::write(&grants, uniform_grants).unwrap();
    let service = harness.start().await;
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let allowed = &fixture["allowed"];
    let withdrawn = &fixture["withdrawn"];
    let query = fixture["query"].as_str().unwrap();
    publish_fixture(&service, "writer-a", "docs", &fixture["superseded"], None).await;
    let previous = fixture["superseded"]["revision"].as_str().unwrap();
    publish_fixture(&service, "writer-a", "docs", allowed, Some(previous)).await;
    publish_fixture(&service, "writer-a", "docs", &fixture["excluded"], None).await;
    publish_fixture(&service, "writer-a", "docs", withdrawn, None).await;
    publish_fixture(
        &service,
        "writer-b",
        "docs",
        &fixture["otherConsumer"],
        None,
    )
    .await;
    publish_fixture(
        &service,
        "writer-a",
        "archive",
        &fixture["otherDomain"],
        None,
    )
    .await;

    for mode in ["text", "semantic"] {
        let body = json!({ "query": query, "mode": mode, "limit": 1 });
        let uniform = service.search_body(Some("reader-a"), &body).await;
        assert_eq!(uniform.status, StatusCode::OK, "{}", uniform.body);
        assert_eq!(
            uniform.body["results"][0]["sourceKey"],
            fixture["excluded"]["sourceKey"]
        );
        assert_eq!(
            restricted_search(&service, &body).await.status,
            StatusCode::FORBIDDEN
        );
    }
    service.stop().await;
    let backup = harness.backup().await;

    std::fs::write(&grants, GRANTS).unwrap();
    let service = harness.start().await;
    let openapi = service
        .request(None, Method::GET, "/openapi.json", None)
        .await;
    assert_eq!(openapi.status, StatusCode::OK);
    assert!(openapi.body["paths"]["/v1/domains/{domain}/search/restricted"]["post"].is_object());
    assert!(openapi.body["paths"]["/v1/domains/{domain}/sources/{key}"]["delete"]["responses"]["204"]
        ["headers"]["Yaker-Withdrawal-Semantics"].is_object());
    let schema = &openapi.body["components"]["schemas"]["RestrictedSearchBody"];
    assert!(
        schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("sourceRevisions"))
    );
    assert_eq!(schema["properties"]["sourceRevisions"]["maxItems"], 256);

    let current = pair(allowed);
    let stale = pair(&fixture["superseded"]);
    let retired = pair(withdrawn);
    let foreign_pair =
        json!({ "sourceKey": allowed["sourceKey"], "revision": withdrawn["revision"] });
    let wrong_key = json!({ "sourceKey": withdrawn["sourceKey"], "revision": allowed["revision"] });

    let mut changed_locator = publication(allowed, Some(previous));
    changed_locator["reference"] = json!("domusmind:document/other/publication-2");
    let conflict = service
        .request(
            Some("writer-a"),
            Method::PUT,
            &format!(
                "/v1/domains/docs/sources/{}",
                allowed["sourceKey"].as_str().unwrap()
            ),
            Some(&changed_locator),
        )
        .await;
    assert_eq!(conflict.status, StatusCode::CONFLICT);
    assert_eq!(conflict.code(), "revision_reused");

    assert_eq!(
        service
            .withdraw("writer-a", withdrawn["sourceKey"].as_str().unwrap(), "r3")
            .await
            .status,
        StatusCode::NO_CONTENT
    );

    for mode in ["text", "semantic"] {
        let body = json!({
            "query": query,
            "mode": mode,
            "limit": 1,
            "sourceRevisions": [current, stale, retired, foreign_pair, current]
        });
        let restricted = restricted_search(&service, &body).await;
        assert_eq!(restricted.status, StatusCode::OK, "{}", restricted.body);
        assert_eq!(
            restricted.body["results"],
            json!([{
                "text": allowed["text"],
                "sourceKey": allowed["sourceKey"],
                "revision": allowed["revision"],
                "reference": allowed["reference"],
                "startLine": 1,
                "endLine": 2
            }])
        );

        let mut all = body.clone();
        all["limit"] = json!(20);
        let all_results = restricted_search(&service, &all).await;
        assert_eq!(all_results.status, StatusCode::OK, "{}", all_results.body);
        assert_eq!(all_results.body, restricted.body);

        // A stale revision and the same revision label at the wrong key must not
        // combine into a permitted pair. Even the current revision cannot appear.
        let stale_only = json!({
            "query": query, "mode": mode, "limit": 5,
            "sourceRevisions": [stale, retired, foreign_pair, wrong_key]
        });
        let reply = restricted_search(&service, &stale_only).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        assert_eq!(reply.body, json!({"results":[]}));

        for (client, path, status) in [
            (None, RESTRICTED_PATH, StatusCode::UNAUTHORIZED),
            (
                Some("reader-a"),
                "/v1/domains/docs/search",
                StatusCode::FORBIDDEN,
            ),
            (
                Some("reader-a"),
                "/v1/domains/archive/search/restricted",
                StatusCode::FORBIDDEN,
            ),
            (Some("writer-a"), RESTRICTED_PATH, StatusCode::FORBIDDEN),
            (Some("stranger"), RESTRICTED_PATH, StatusCode::FORBIDDEN),
            (Some("writer-b"), RESTRICTED_PATH, StatusCode::FORBIDDEN),
        ] {
            let reply = service
                .request(client, Method::POST, path, Some(&body))
                .await;
            assert_eq!(reply.status, status, "{}", reply.body);
            assert!(reply.body.get("results").is_none());
        }

        let other = service.search("writer-b", query, mode).await;
        assert_eq!(other.status, StatusCode::OK, "{}", other.body);
        assert_eq!(
            other.body["results"][0]["reference"],
            fixture["otherConsumer"]["reference"]
        );
        let archive = service
            .request(
                Some("writer-a"),
                Method::POST,
                "/v1/domains/archive/search",
                Some(&json!({"query":query,"mode":mode})),
            )
            .await;
        assert_eq!(archive.status, StatusCode::OK, "{}", archive.body);
        assert_eq!(
            archive.body["results"][0]["reference"],
            fixture["otherDomain"]["reference"]
        );
    }

    publish_fixture(&service, "writer-a", "docs", &fixture["uncited"], None).await;
    wire_contract::verify(&harness, &service, "candidate", &[]).await;

    let response = reqwest::Client::new()
        .post(service.url(RESTRICTED_PATH))
        .bearer_auth(harness.signer.token("reader-a"))
        .header("content-type", "application/json")
        .body(r#"{"query":"lentejas","mode":"text","sourceRevisions":[],"sourceRevisions":[]}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json::<Value>().await.unwrap()["error"]["code"],
        "invalid_source_scope"
    );

    harness.fake.set_mode(Mode::Down);
    for (mode, status) in [
        ("text", StatusCode::OK),
        ("semantic", StatusCode::SERVICE_UNAVAILABLE),
    ] {
        let reply = restricted_search(
            &service,
            &json!({"query":query,"mode":mode,"sourceRevisions":[current]}),
        )
        .await;
        assert_eq!(reply.status, status, "{}", reply.body);
    }
    harness.fake.set_mode(Mode::Normal);
    service.stop().await;

    harness.use_database(&backup);
    let mut db = harness.db().await;
    let active_before_replay: bool = sqlx::query_scalar(
        "SELECT active_revision_id IS NOT NULL FROM sources WHERE source_key = 'menu/retirado'",
    )
    .fetch_one(&mut db)
    .await
    .unwrap();
    assert!(active_before_replay);
    db.close().await.unwrap();

    let journal = harness.dir.join("withdrawals.jsonl");
    let entries = std::fs::read(&journal).unwrap();
    std::fs::remove_file(&journal).unwrap();
    let missing = harness
        .try_start()
        .await
        .err()
        .expect("missing journal must prevent serving");
    assert!(
        missing
            .to_string()
            .contains("cannot open the withdrawal journal")
    );
    std::fs::write(&journal, b"incomplete entry\n").unwrap();
    let damaged = harness
        .try_start()
        .await
        .err()
        .expect("damaged journal must prevent serving");
    assert!(
        damaged
            .to_string()
            .contains("invalid withdrawal journal entry")
    );
    std::fs::write(&journal, entries).unwrap();

    let restored = harness.start().await;
    wire_contract::verify(
        &harness,
        &restored,
        "candidate",
        &["allowed-text", "allowed-semantic"],
    )
    .await;
    restored.stop().await;
    harness.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires an isolated PostgreSQL with pgvector; set DATABASE_URL"]
async fn exact_retirement_fences_delayed_publication_even_after_restoring_empty_backup() {
    let mut harness = Harness::new().await;
    std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
    let service = harness.start().await;
    service.stop().await;
    let backup = harness.backup().await;

    let service = harness.start().await;
    let key = "menu-publicacion-retrasada";
    let revision = "r1";
    let text = "Menú sintético. El viernes hay garbanzos con arroz.";

    let denied = service.withdraw("stranger", key, revision).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    assert!(!denied.headers.contains_key("yaker-withdrawal-semantics"));
    for _ in 0..2 {
        assert_retirement_receipt(service.withdraw("writer-a", key, revision).await);
    }
    let journal = harness.dir.join("withdrawals.jsonl");
    assert_eq!(
        std::fs::read_to_string(&journal).unwrap().lines().count(),
        1
    );
    let late = service.publish("writer-a", key, revision, text, None).await;
    assert_eq!(late.status, StatusCode::CONFLICT);
    assert_eq!(late.code(), "revision_reused");

    // An exact retirement cannot cross domains or consumers.
    publish_fixture(
        &service,
        "writer-a",
        "archive",
        &json!({
            "sourceKey": key, "revision": revision, "text": text, "reference": "synthetic:archive"
        }),
        None,
    )
    .await;
    let other = service
        .publish_and_settle("writer-b", key, revision, text, None)
        .await;
    assert_eq!(other["activeRevision"], revision);

    let new = service
        .publish_and_settle("writer-a", key, "r2", text, None)
        .await;
    assert_eq!(new["activeRevision"], "r2");
    let obsolete = service
        .withdraw("writer-a", key, "unrelated-revision")
        .await;
    assert_eq!(obsolete.status, StatusCode::CONFLICT);
    assert_eq!(obsolete.code(), "revision_mismatch");
    assert!(!obsolete.headers.contains_key("yaker-withdrawal-semantics"));
    assert_retirement_receipt(service.withdraw("writer-a", key, revision).await);
    let allowed = restricted_search(
        &service,
        &json!({
            "query": "garbanzos", "mode": "text",
            "sourceRevisions": [{"sourceKey": key, "revision": "r2"}]
        }),
    )
    .await;
    assert_eq!(allowed.body["results"][0]["revision"], "r2");

    // If publication wins the source lock, the withdrawal also fences its queued work.
    let queued_key = "menu-publicacion-encolada";
    harness.fake.hold(true);
    let queued = service
        .publish("writer-a", queued_key, revision, text, None)
        .await;
    assert_eq!(queued.status, StatusCode::ACCEPTED);
    assert_retirement_receipt(service.withdraw("writer-a", queued_key, revision).await);
    harness.fake.hold(false);
    let cancelled = service
        .settle("writer-a", queued.body["id"].as_str().unwrap())
        .await;
    assert_eq!(cancelled["failure"]["code"], "withdrawn");
    service.stop().await;

    // This copy has no scopes, source rows, revisions, jobs, or retirement records.
    harness.use_database(&backup);
    let service = harness.start().await;
    for key in [key, queued_key] {
        let late = service.publish("writer-a", key, revision, text, None).await;
        assert_eq!(late.status, StatusCode::CONFLICT);
        assert_eq!(late.code(), "revision_reused");
        assert_retirement_receipt(service.withdraw("writer-a", key, revision).await);
        for mode in ["text", "semantic"] {
            let response = restricted_search(
                &service,
                &json!({
                    "query": "garbanzos", "mode": mode,
                    "sourceRevisions": [{"sourceKey": key, "revision": revision}]
                }),
            )
            .await;
            assert_eq!(response.status, StatusCode::OK);
            assert_eq!(response.body, json!({"results":[]}));
        }
    }

    // Replaying the same journal twice must not fence another revision.
    let fresh = service
        .publish_and_settle("writer-a", key, "r2", text, None)
        .await;
    assert_eq!(fresh["activeRevision"], "r2");
    service.stop().await;
    let service = harness.start().await;
    let current = restricted_search(
        &service,
        &json!({
            "query": "garbanzos", "mode": "semantic",
            "sourceRevisions": [{"sourceKey": key, "revision": "r2"}]
        }),
    )
    .await;
    assert_eq!(current.body["results"][0]["revision"], "r2");
    service.stop().await;
    harness.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "opt-in latency measurement; set DATABASE_URL and run with --release --ignored --nocapture"]
async fn measure_restricted_search_latency() {
    const SAMPLES: usize = 60;
    const WARMUP: usize = 10;
    println!("sources,passages,mode,asserted_pairs,body_bytes,p50_ms,p95_ms");
    for sources in [500, 5_000] {
        let mut harness = Harness::new().await;
        harness.fake.set_dimensions(1024);
        harness.set("YAKER_EMBEDDINGS_DIMENSIONS", "1024");
        let service = harness.start().await;
        let mut db = harness.db().await;
        sqlx::query("SELECT set_config('fixture.sources', $1, false)")
            .bind(sources.to_string())
            .execute(&mut db)
            .await
            .unwrap();
        sqlx::raw_sql(include_str!("fixtures/restricted-search/benchmark.sql"))
            .execute(&mut db)
            .await
            .unwrap();
        db.close().await.unwrap();

        service.stop().await;

        for restricted in [false, true] {
            if restricted {
                std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
            }
            let service = harness.start().await;
            let sizes: &[usize] = if restricted { &[1, 16, 64, 256] } else { &[0] };
            for mode in ["text", "semantic"] {
                for &size in sizes {
                    let mut body = json!({"query":"martes lentejas","mode":mode,"limit":5});
                    if restricted {
                        body["sourceRevisions"] = json!(
                            (1..=size)
                                .map(|i| {
                                    json!({"sourceKey":format!("menu/{i:05}"),"revision":"r1"})
                                })
                                .collect::<Vec<_>>()
                        );
                    }
                    let mut times = Vec::with_capacity(SAMPLES);
                    for i in 0..(WARMUP + SAMPLES) {
                        let start = Instant::now();
                        let reply = if restricted {
                            restricted_search(&service, &body).await
                        } else {
                            service.search_body(Some("reader-a"), &body).await
                        };
                        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
                        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
                        let results = reply.body["results"].as_array().unwrap();
                        let count = if size == 1 { 4 } else { 5 };
                        assert_eq!(results.len(), count);
                        if restricted {
                            assert!(results.iter().all(|result| {
                                let key = result["sourceKey"].as_str().unwrap();
                                key.strip_prefix("menu/").unwrap().parse::<usize>().unwrap() <= size
                            }));
                        }
                        if i >= WARMUP {
                            times.push(elapsed);
                        }
                    }
                    times.sort_by(f64::total_cmp);
                    println!(
                        "{sources},{},{mode},{size},{},{:.3},{:.3}",
                        sources * 4,
                        body.to_string().len(),
                        times[SAMPLES.div_ceil(2) - 1],
                        times[(SAMPLES * 95).div_ceil(100) - 1]
                    );
                }
            }
            service.stop().await;
        }
        harness.finish().await;
    }
}
