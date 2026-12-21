//! End-to-end checks of the retrieval spec against PostgreSQL with pgvector and a fake
//! embeddings endpoint. Run with `DATABASE_URL=... cargo test -- --include-ignored`.

mod support;

use std::time::Duration;

use axum::http::StatusCode;
use serde_json::json;
use support::{Harness, Mode, Signer};

const GUIDE_V1: &str = "# Returns\n\nItems can be returned within 30 days.\nUse form RMA-4471 for every return.\n\n## Refunds\n\nRefunds reach the original card within five days.";
const GUIDE_V2: &str =
    "# Returns\n\nItems can be returned within 60 days.\nUse form RMA-5000 for every return.";

/// DENY and SCOPE: read access only searches, and identical keys in two consumers stay apart.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn access_is_scoped_and_checked_before_anything_changes() {
    let harness = Harness::new().await;
    let svc = harness.start().await;

    let a = svc
        .publish_and_settle("writer-a", "guide.md", "a1", GUIDE_V1, None)
        .await;
    assert_eq!(a["state"], "ready", "{a}");
    let b = svc
        .publish_and_settle("writer-b", "guide.md", "b1", GUIDE_V2, None)
        .await;
    assert_eq!(b["state"], "ready", "{b}");

    // Read access can search but cannot publish, inspect operations or withdraw.
    let denied = svc
        .publish("reader-a", "guide.md", "a2", GUIDE_V2, Some("a1"))
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    assert_eq!(denied.code(), "forbidden");
    let denied = svc.operation("reader-a", a["id"].as_str().unwrap()).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    let denied = svc.withdraw("reader-a", "guide.md", "a1").await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    assert_eq!(
        svc.hits("reader-a", "RMA-4471", "text").await,
        vec![("guide.md".to_string(), "a1".to_string())]
    );
    assert!(svc.hits("reader-a", "RMA-5000", "text").await.is_empty());

    // A client without grants and a request without a token are refused.
    assert_eq!(
        svc.search("stranger", "RMA", "text").await.status,
        StatusCode::FORBIDDEN
    );
    let anonymous = svc
        .search_body(None, &json!({ "query": "RMA", "mode": "text" }))
        .await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
    assert_eq!(anonymous.headers["www-authenticate"], "Bearer");
    assert!(
        !anonymous.body["error"]["requestId"]
            .as_str()
            .unwrap()
            .is_empty()
    );

    // A token signed by a key the issuer does not publish is refused.
    let forged = Signer::new("test-key").token("writer-a");
    let forged = reqwest::Client::new()
        .post(svc.url("/v1/domains/docs/search"))
        .bearer_auth(forged)
        .json(&json!({ "query": "RMA", "mode": "text" }))
        .send()
        .await
        .unwrap();
    assert_eq!(forged.status().as_u16(), 401);

    // Each consumer sees only its own collection, in both modes.
    assert_eq!(
        svc.hits("writer-a", "every return", "text").await,
        vec![("guide.md".to_string(), "a1".to_string())]
    );
    assert_eq!(
        svc.hits("writer-b", "every return", "text").await,
        vec![("guide.md".to_string(), "b1".to_string())]
    );
    for (key, revision) in svc
        .hits("writer-b", "returned within days", "semantic")
        .await
    {
        assert_eq!((key.as_str(), revision.as_str()), ("guide.md", "b1"));
    }
    let foreign = svc.operation("writer-b", a["id"].as_str().unwrap()).await;
    assert_eq!(foreign.status, StatusCode::NOT_FOUND);
    let unknown = svc
        .operation("writer-b", &uuid::Uuid::new_v4().to_string())
        .await;
    assert_eq!(foreign.body["error"]["code"], unknown.body["error"]["code"]);

    svc.stop().await;
    harness.finish().await;
}

/// SIZE: the default limit accepts exactly 1 MiB, and unsupported input creates no revision.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn input_is_bounded_utf8_text() {
    let harness = Harness::new().await;
    let svc = harness.start().await;
    let line = "word ".repeat(19) + "end\n";
    let mut exact = line.repeat(1_048_576 / line.len());
    exact.push_str(&"x".repeat(1_048_576 - exact.len()));
    assert_eq!(exact.len(), 1_048_576);

    let body = |text: &str, media: &str| json!({ "revision": "r1", "mediaType": media, "text": text, "expectedRevision": null });
    let accepted = svc
        .put_json(Some("writer-a"), "exact", &body(&exact, "text/plain"))
        .await;
    assert_eq!(accepted.status, StatusCode::ACCEPTED, "{}", accepted.body);
    assert!(accepted.headers.contains_key("location"));

    let over = format!("{exact}x");
    let refused = svc
        .put_json(Some("writer-a"), "over", &body(&over, "text/plain"))
        .await;
    assert_eq!(refused.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(refused.code(), "source_too_large");

    let pdf = svc
        .put_json(
            Some("writer-a"),
            "manual.pdf",
            &body("%PDF-1.7", "application/pdf"),
        )
        .await;
    assert_eq!(pdf.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);

    let mut invalid =
        br#"{"revision":"r1","mediaType":"text/plain","expectedRevision":null,"text":""#.to_vec();
    invalid.extend_from_slice(&[0xff, 0xfe]);
    invalid.extend_from_slice(br#""}"#);
    let invalid = svc.put_bytes(Some("writer-a"), "bad", invalid).await;
    assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(invalid.code(), "invalid_utf8");

    let blank = svc
        .put_json(Some("writer-a"), "blank", &body(" \n\t ", "text/plain"))
        .await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(blank.code(), "blank_text");

    let missing = svc
        .put_json(
            Some("writer-a"),
            "guide.md",
            &json!({ "revision": "r1", "mediaType": "text/markdown", "text": "hello" }),
        )
        .await;
    assert_eq!(missing.code(), "precondition_required");

    let mut db = harness.db().await;
    let keys: Vec<String> = sqlx::query_scalar(
        "SELECT s.source_key FROM revisions r JOIN sources s ON s.id = r.source_id ORDER BY 1",
    )
    .fetch_all(&mut db)
    .await
    .unwrap();
    assert_eq!(keys, vec!["exact".to_string()]);

    svc.stop().await;
    harness.finish().await;
}

/// REPLACE: retries are idempotent, revisions cannot be reused, and a replacement is all or nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn replacement_is_idempotent_and_atomic() {
    let harness = Harness::new().await;
    let svc = harness.start().await;

    let first = svc
        .publish("writer-a", "guide.md", "v1", GUIDE_V1, None)
        .await;
    assert_eq!(first.status, StatusCode::ACCEPTED, "{}", first.body);
    let id = first.body["id"].as_str().unwrap().to_string();
    for _ in 0..2 {
        let retry = svc
            .publish("writer-a", "guide.md", "v1", GUIDE_V1, None)
            .await;
        assert_eq!(retry.status, StatusCode::OK, "{}", retry.body);
        assert_eq!(retry.body["id"], id.as_str());
    }
    assert_eq!(svc.settle("writer-a", &id).await["state"], "ready");
    let mut db = harness.db().await;
    let operations: i64 = sqlx::query_scalar("SELECT count(*) FROM operations")
        .fetch_one(&mut db)
        .await
        .unwrap();
    assert_eq!(operations, 1);

    let reused = svc
        .publish("writer-a", "guide.md", "v1", GUIDE_V2, Some("v1"))
        .await;
    assert_eq!(reused.status, StatusCode::CONFLICT);
    assert_eq!(reused.code(), "revision_reused");

    let stale = svc
        .publish("writer-a", "guide.md", "v2", GUIDE_V2, Some("v0"))
        .await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    assert_eq!(stale.code(), "revision_mismatch");

    // The endpoint refuses the replacement's input, so the replacement fails during indexing.
    harness.fake.set_mode(Mode::Reject);
    let failed = svc
        .publish_and_settle("writer-a", "guide.md", "v2", GUIDE_V2, Some("v1"))
        .await;
    assert_eq!(failed["state"], "failed", "{failed}");
    assert_eq!(failed["failure"]["code"], "embedding_input_rejected");
    assert_eq!(failed["activeRevision"], "v1");
    harness.fake.set_mode(Mode::Normal);

    let only_v1 = vec![("guide.md".to_string(), "v1".to_string())];
    assert_eq!(svc.hits("writer-a", "RMA-4471", "text").await, only_v1);
    assert!(svc.hits("writer-a", "RMA-5000", "text").await.is_empty());
    for hit in svc
        .hits("writer-a", "returned within days", "semantic")
        .await
    {
        assert_eq!(hit, only_v1[0]);
    }

    // A successful replacement takes over both modes at once.
    let replaced = svc
        .publish_and_settle("writer-a", "guide.md", "v3", GUIDE_V2, Some("v1"))
        .await;
    assert_eq!(replaced["state"], "ready", "{replaced}");
    assert!(svc.hits("writer-a", "RMA-4471", "text").await.is_empty());
    for hit in svc
        .hits("writer-a", "returned within days", "semantic")
        .await
    {
        assert_eq!(hit, ("guide.md".to_string(), "v3".to_string()));
    }

    svc.stop().await;
    harness.finish().await;
}

/// WITHDRAW: a withdrawal during indexing wins over the late result.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn withdrawal_stops_a_replacement_in_flight() {
    let harness = Harness::new().await;
    let svc = harness.start().await;
    svc.publish_and_settle("writer-a", "guide.md", "v1", GUIDE_V1, None)
        .await;

    harness.fake.hold(true);
    let calls = harness.fake.calls();
    let pending = svc
        .publish("writer-a", "guide.md", "v2", GUIDE_V2, Some("v1"))
        .await;
    assert_eq!(pending.status, StatusCode::ACCEPTED);
    for _ in 0..100 {
        if harness.fake.calls() > calls {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(harness.fake.calls() > calls, "indexing did not start");

    let withdrawn = svc.withdraw("writer-a", "guide.md", "v1").await;
    assert_eq!(
        withdrawn.status,
        StatusCode::NO_CONTENT,
        "{}",
        withdrawn.body
    );
    harness.fake.hold(false);

    let outcome = svc
        .settle("writer-a", pending.body["id"].as_str().unwrap())
        .await;
    assert_eq!(outcome["state"], "failed", "{outcome}");
    assert_eq!(outcome["failure"]["code"], "withdrawn");
    tokio::time::sleep(Duration::from_millis(500)).await;
    for query in ["RMA-4471", "RMA-5000", "returned"] {
        assert!(svc.hits("writer-a", query, "text").await.is_empty());
        assert!(svc.hits("writer-a", query, "semantic").await.is_empty());
    }

    // Repeating the completed withdrawal is harmless, and the withdrawn revision cannot return.
    assert_eq!(
        svc.withdraw("writer-a", "guide.md", "v1").await.status,
        StatusCode::NO_CONTENT
    );
    let reused = svc
        .publish("writer-a", "guide.md", "v1", GUIDE_V1, None)
        .await;
    assert_eq!(reused.code(), "revision_reused");

    svc.stop().await;
    harness.finish().await;
}

/// RESTORE: restoring a backup from before a withdrawal does not bring the source back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn withdrawal_survives_a_restored_backup() {
    let mut harness = Harness::new().await;
    let svc = harness.start().await;
    svc.publish_and_settle("writer-a", "guide.md", "v1", GUIDE_V1, None)
        .await;
    svc.publish_and_settle("writer-a", "other.md", "o1", GUIDE_V2, None)
        .await;
    svc.stop().await;

    let backup = harness.backup().await;

    let svc = harness.start().await;
    assert_eq!(
        svc.withdraw("writer-a", "guide.md", "v1").await.status,
        StatusCode::NO_CONTENT
    );
    svc.stop().await;

    harness.use_database(&backup);
    let svc = harness.start().await;
    assert!(svc.hits("writer-a", "RMA-4471", "text").await.is_empty());
    for hit in svc
        .hits("writer-a", "returned within days", "semantic")
        .await
    {
        assert_eq!(hit.0, "other.md");
    }
    assert_eq!(
        svc.hits("writer-a", "RMA-5000", "text").await,
        vec![("other.md".to_string(), "o1".to_string())]
    );

    svc.stop().await;
    harness.finish().await;
}

/// RETAIN: withdrawn text is erased after the period, and kept but unreachable without one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn withdrawn_text_is_erased_only_when_a_period_is_set() {
    let mut harness = Harness::new().await;
    let svc = harness.start().await;
    svc.publish_and_settle("writer-a", "kept.md", "k1", GUIDE_V1, None)
        .await;
    assert_eq!(
        svc.withdraw("writer-a", "kept.md", "k1").await.status,
        StatusCode::NO_CONTENT
    );
    tokio::time::sleep(Duration::from_secs(2)).await;
    let mut db = harness.db().await;
    let kept: Option<String> =
        sqlx::query_scalar("SELECT content FROM revisions WHERE revision = 'k1'")
            .fetch_one(&mut db)
            .await
            .unwrap();
    assert_eq!(kept.as_deref(), Some(GUIDE_V1));
    assert!(svc.hits("writer-a", "RMA-4471", "text").await.is_empty());
    svc.stop().await;

    harness.set("YAKER_ERASURE_PERIOD", "1s");
    harness.set("YAKER_PURGE_INTERVAL", "1s");
    let svc = harness.start().await;
    svc.publish_and_settle("writer-a", "erased.md", "e1", GUIDE_V2, None)
        .await;
    assert_eq!(
        svc.withdraw("writer-a", "erased.md", "e1").await.status,
        StatusCode::NO_CONTENT
    );

    let mut erased = false;
    for _ in 0..50 {
        let (content, passages, vectors): (Option<String>, i64, i64) = sqlx::query_as(
            "SELECT r.content,
                    (SELECT count(*) FROM passages p WHERE p.revision_id = r.id),
                    (SELECT count(*) FROM passage_vectors v JOIN passages p ON p.id = v.passage_id
                     WHERE p.revision_id = r.id)
             FROM revisions r WHERE r.revision = 'e1'",
        )
        .fetch_one(&mut db)
        .await
        .unwrap();
        if content.is_none() && passages == 0 && vectors == 0 {
            erased = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert!(erased, "withdrawn text was not erased");

    svc.stop().await;
    harness.finish().await;
}

/// LIMIT and traceability: configured bounds hold and every excerpt matches its lines.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn results_are_bounded_and_traceable() {
    let harness = Harness::new().await;
    let svc = harness.start().await;
    let text: String = (1..=300)
        .map(|i| format!("Line {i} covers return rule {i} for orders.\n"))
        .collect();
    let mut body = json!({ "revision": "r1", "mediaType": "text/plain", "text": text, "expectedRevision": null });
    body["reference"] = json!("https://docs.test/rules");
    let reply = svc.put_json(Some("writer-a"), "rules.txt", &body).await;
    assert_eq!(reply.status, StatusCode::ACCEPTED);
    let done = svc
        .settle("writer-a", reply.body["id"].as_str().unwrap())
        .await;
    assert_eq!(done["state"], "ready", "{done}");

    let search = |query: String, limit: serde_json::Value| {
        let body = json!({ "query": query, "mode": "text", "limit": limit });
        let svc = &svc;
        async move { svc.search_body(Some("reader-a"), &body).await }
    };
    assert_eq!(
        search("é".repeat(2000), json!(20)).await.status,
        StatusCode::OK
    );
    for (query, limit, code) in [
        ("é".repeat(2001), json!(5), "invalid_query"),
        ("return".to_string(), json!(0), "invalid_limit"),
        ("return".to_string(), json!(21), "invalid_limit"),
        ("return".to_string(), json!(2.5), "invalid_limit"),
    ] {
        let reply = search(query, limit).await;
        assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(reply.code(), code);
    }
    let bad_mode = svc
        .search_body(Some("reader-a"), &json!({ "query": "x", "mode": "hybrid" }))
        .await;
    assert_eq!(bad_mode.code(), "invalid_mode");

    let lines: Vec<&str> = text.lines().collect();
    for mode in ["text", "semantic"] {
        let reply = svc
            .search_body(
                Some("reader-a"),
                &json!({ "query": "return rule orders", "mode": mode }),
            )
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        let results = reply.body["results"].as_array().unwrap();
        assert_eq!(results.len(), 5, "default count in {mode} mode");
        for result in results {
            assert_eq!(result["sourceKey"], "rules.txt");
            assert_eq!(result["revision"], "r1");
            assert_eq!(result["reference"], "https://docs.test/rules");
            let start = result["startLine"].as_u64().unwrap() as usize;
            let end = result["endLine"].as_u64().unwrap() as usize;
            assert_eq!(result["text"], lines[start - 1..end].join("\n"));
        }
    }

    svc.stop().await;
    harness.finish().await;
}

/// A natural-language question ranks the complete identifier above common words and near matches.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn text_search_prioritizes_complete_identifiers() {
    let harness = Harness::new().await;
    let svc = harness.start().await;
    for (key, text) in [
        ("common.md", "What does this mean? What does this mean?"),
        (
            "similar.md",
            "What does PRODUCT0610 mean? BR-REFUND-002 is another rule.",
        ),
        (
            "correct.md",
            "PRODUCT061 flags a missing relationship. BR-REFUND-001 defines eligibility.",
        ),
    ] {
        let result = svc
            .publish_and_settle("writer-a", key, "r1", text, None)
            .await;
        assert_eq!(result["state"], "ready", "{result}");
    }
    for query in [
        "What does PRODUCT061 mean?",
        "What does BR-REFUND-001 mean?",
    ] {
        let reply = svc
            .search_body(
                Some("reader-a"),
                &json!({"query": query, "mode": "text", "limit": 1}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        assert_eq!(
            reply.body["results"][0]["sourceKey"], "correct.md",
            "{query}"
        );
    }
    svc.stop().await;
    harness.finish().await;
}

/// PROFILE: vectors of another length or model are refused, and a new profile rebuilds the index.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn only_compatible_vectors_are_stored_or_compared() {
    let mut harness = Harness::new().await;
    let svc = harness.start().await;
    svc.publish_and_settle("writer-a", "guide.md", "v1", GUIDE_V1, None)
        .await;

    harness.fake.set_mode(Mode::WrongDims);
    let wrong = svc
        .publish_and_settle("writer-a", "other.md", "o1", GUIDE_V2, None)
        .await;
    assert_eq!(wrong["state"], "failed");
    assert_eq!(wrong["failure"]["code"], "embedding_incompatible");
    assert!(svc.hits("writer-a", "RMA-5000", "text").await.is_empty());
    let semantic = svc
        .search("writer-a", "returned within days", "semantic")
        .await;
    assert_eq!(semantic.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(semantic.code(), "embedding_incompatible");
    svc.stop().await;

    // The startup probe notices another model behind the route and holds new work.
    harness.fake.set_mode(Mode::WrongModel);
    let svc = harness.start().await;
    let semantic = svc
        .search("writer-a", "returned within days", "semantic")
        .await;
    assert_eq!(semantic.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(semantic.code(), "embedding_incompatible");
    let other = svc
        .publish_and_settle("writer-a", "third.md", "t1", GUIDE_V2, None)
        .await;
    assert_eq!(other["failure"]["code"], "embedding_route_changed");
    assert_eq!(other["failure"]["retryable"], true);
    svc.stop().await;

    // Reusing a profile ID for other dimensions is refused at startup.
    harness.fake.set_mode(Mode::Normal);
    harness.fake.set_dimensions(32);
    harness.set("YAKER_EMBEDDINGS_DIMENSIONS", "32");
    let refused = format!(
        "{:#}",
        harness.try_start().await.err().expect("startup refused")
    );
    assert!(refused.contains("YAKER_EMBEDDINGS_PROFILE"), "{refused}");

    // A new profile rebuilds the index from stored sources before semantic search uses it.
    harness.set("YAKER_EMBEDDINGS_PROFILE", "bow-32");
    let svc = harness.start().await;
    let mut rebuilt = false;
    for _ in 0..100 {
        let reply = svc
            .search("writer-a", "returned within days", "semantic")
            .await;
        if reply.status == StatusCode::OK {
            if !reply.body["results"].as_array().unwrap().is_empty() {
                rebuilt = true;
                break;
            }
        } else {
            assert_eq!(reply.code(), "semantic_index_rebuilding", "{}", reply.body);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(rebuilt, "the index was not rebuilt");
    let mut db = harness.db().await;
    let generations: Vec<(String, String)> =
        sqlx::query_as("SELECT profile, state FROM index_generations ORDER BY id")
            .fetch_all(&mut db)
            .await
            .unwrap();
    assert_eq!(
        generations,
        vec![
            ("bow-64".to_string(), "retired".to_string()),
            ("bow-32".to_string(), "active".to_string())
        ]
    );
    let stray: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM passage_vectors v JOIN index_generations g ON g.id = v.generation_id
         WHERE g.profile = 'bow-64'",
    )
    .fetch_one(&mut db)
    .await
    .unwrap();
    assert_eq!(stray, 0);

    svc.stop().await;
    harness.finish().await;
}

/// OUTAGE: text search keeps working when the embeddings endpoint is down.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL with pgvector; set DATABASE_URL"]
async fn text_search_survives_an_embeddings_outage() {
    let harness = Harness::new().await;
    let svc = harness.start().await;
    svc.publish_and_settle("writer-a", "guide.md", "v1", GUIDE_V1, None)
        .await;

    harness.fake.set_mode(Mode::Down);
    assert_eq!(
        svc.hits("reader-a", "RMA-4471", "text").await,
        vec![("guide.md".to_string(), "v1".to_string())]
    );
    let semantic = svc.search("reader-a", "RMA-4471", "semantic").await;
    assert_eq!(semantic.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(semantic.code(), "embeddings_unavailable");
    assert_eq!(semantic.body["error"]["retryable"], true);

    let ready = reqwest::get(svc.url("/health/ready")).await.unwrap();
    assert_eq!(ready.status().as_u16(), 200);

    svc.stop().await;
    harness.finish().await;
}
