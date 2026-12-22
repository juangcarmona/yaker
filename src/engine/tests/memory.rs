//! Native HTTP and disposable PostgreSQL for explicit private memory and handoffs.
mod support;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use reqwest::{Client, Method, Response};
use serde_json::{Value, json};
use support::{Harness, Signer};
use uuid::Uuid;

const GRANTS: &str = r#"
[[clients]]
id = "dolphin"
consumer = "herd-pilot"
memory = true

[[clients]]
id = "editorial-specialist"
consumer = "herd-pilot"
memory = true

[[clients]]
id = "another-agent"
consumer = "herd-pilot"
memory = true

[[clients]]
id = "foreign"
consumer = "other"
memory = true

[[clients]]
id = "legacy"
consumer = "herd-pilot"
[[clients.grants]]
domain = "docs"
actions = ["read", "write"]
"#;

struct Api<'a> {
    signer: &'a Signer,
    base: String,
    http: Client,
}

impl Api<'_> {
    async fn call(&self, agent: &str, method: Method, path: &str, body: Option<Value>) -> Response {
        let request = self
            .http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(self.signer.token(agent));
        match body {
            Some(body) => request.json(&body),
            None => request,
        }
        .send()
        .await
        .unwrap()
    }
}

async fn checked(response: Response, status: StatusCode) -> Value {
    assert_eq!(response.status(), status, "unexpected response status");
    let body = response.bytes().await.unwrap();
    if body.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires disposable PostgreSQL with pgvector; set DATABASE_URL"]
async fn private_revision_restart_complete_handoff_and_revocation() {
    let harness = Harness::new().await;
    std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
    let service = harness.start().await;
    let mut api = Api {
        signer: &harness.signer,
        base: service.base.clone(),
        http: Client::new(),
    };
    let spaces = "/v1/memory/spaces";
    let expires = Utc::now() + Duration::hours(1);
    let new_space = |purpose| Some(json!({ "purpose": purpose, "expiresAt": expires }));
    checked(
        api.call("legacy", Method::POST, spaces, new_space("agent"))
            .await,
        StatusCode::FORBIDDEN,
    )
    .await;
    let id = checked(
        api.call("dolphin", Method::POST, spaces, new_space("agent"))
            .await,
        StatusCode::CREATED,
    )
    .await;
    let space = format!("{}/{}", spaces, id["id"].as_str().unwrap());
    for purpose in ["session", "instance"] {
        let result = checked(
            api.call("dolphin", Method::POST, spaces, new_space(purpose))
                .await,
            StatusCode::CREATED,
        )
        .await;
        assert_ne!(id["id"], result["id"]);
        assert_eq!(result["purpose"], purpose);
    }
    let chosen = Uuid::new_v4();
    let private = Uuid::new_v4();
    let extra = Uuid::new_v4();
    let notes = |id| format!("{space}/entries/{id}");
    let body = |text, revision| Some(json!({ "text": text, "expectedRevision": revision }));
    let original = "Synthetic note: keep the measured finding attached to its evidence.";
    checked(
        api.call("dolphin", Method::PUT, &notes(chosen), body(original, None))
            .await,
        StatusCode::OK,
    )
    .await;
    checked(
        api.call("dolphin", Method::PUT, &notes(chosen), body(original, None))
            .await,
        StatusCode::OK,
    )
    .await;
    checked(
        api.call(
            "dolphin",
            Method::PUT,
            &notes(private),
            body("Dolphin's private test note.", None),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    checked(
        api.call(
            "dolphin",
            Method::PUT,
            &notes(extra),
            body("Synthetic regression evidence.", None),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    for agent in ["editorial-specialist", "another-agent", "foreign"] {
        checked(
            api.call(agent, Method::GET, &notes(chosen), None).await,
            StatusCode::NOT_FOUND,
        )
        .await;
        checked(
            api.call(
                agent,
                Method::PUT,
                &notes(chosen),
                body("foreign write", Some(1)),
            )
            .await,
            StatusCode::NOT_FOUND,
        )
        .await;
    }
    checked(
        api.call("legacy", Method::GET, &notes(chosen), None).await,
        StatusCode::FORBIDDEN,
    )
    .await;
    service.stop().await;
    let service = harness.start().await;
    api.base = service.base.clone();
    let fetched = checked(
        api.call("dolphin", Method::GET, &notes(chosen), None).await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(fetched["text"], original);
    assert_eq!(fetched["revision"], 1);

    let snapshots = format!("{space}/snapshots");
    let start = checked(
        api.call("dolphin", Method::POST, &snapshots, Some(json!({})))
            .await,
        StatusCode::CREATED,
    )
    .await;
    let snapshot = format!("{snapshots}/{}", start["id"].as_str().unwrap());
    checked(
        api.call("editorial-specialist", Method::GET, &snapshot, None)
            .await,
        StatusCode::NOT_FOUND,
    )
    .await;
    let first_page = checked(
        api.call("dolphin", Method::GET, &format!("{snapshot}?limit=1"), None)
            .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(first_page["entries"].as_array().unwrap().len(), 1);
    let after = first_page["nextAfter"].as_i64().unwrap();
    let late = Uuid::new_v4();
    checked(
        api.call(
            "dolphin",
            Method::PUT,
            &notes(late),
            body("New note after the snapshot.", None),
        )
        .await,
        StatusCode::OK,
    )
    .await;
    let remaining = checked(
        api.call(
            "dolphin",
            Method::GET,
            &format!("{snapshot}?after={after}"),
            None,
        )
        .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(remaining["entries"].as_array().unwrap().len(), 2);
    assert!(remaining["nextAfter"].is_null());
    let filtered = checked(
        api.call(
            "dolphin",
            Method::POST,
            &snapshots,
            Some(json!({"query": "regression evidence"})),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    let filtered = format!("{snapshots}/{}", filtered["id"].as_str().unwrap());
    let matched = checked(
        api.call("dolphin", Method::GET, &filtered, None).await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(matched["entries"].as_array().unwrap().len(), 1);
    assert_eq!(matched["entries"][0]["id"], extra.to_string());

    let handoff = format!("{space}/handoffs/{}", Uuid::new_v4());
    let manifest = |recipient| {
        Some(json!({"recipient": recipient, "entries": [
            {"entryId": chosen, "revision": 1},
            {"entryId": extra, "revision": 1}
        ]}))
    };
    checked(
        api.call("dolphin", Method::PUT, &handoff, manifest("foreign"))
            .await,
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    checked(
        api.call(
            "dolphin",
            Method::PUT,
            &handoff,
            manifest("editorial-specialist"),
        )
        .await,
        StatusCode::CREATED,
    )
    .await;
    checked(
        api.call(
            "dolphin",
            Method::PUT,
            &handoff,
            manifest("editorial-specialist"),
        )
        .await,
        StatusCode::NO_CONTENT,
    )
    .await;
    let disclosed = checked(
        api.call("editorial-specialist", Method::GET, &handoff, None)
            .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(disclosed["entries"].as_array().unwrap().len(), 2);
    assert_eq!(disclosed["entries"][0]["text"], original);
    assert!(disclosed["receivedAt"].is_null());
    checked(
        api.call("editorial-specialist", Method::GET, &notes(private), None)
            .await,
        StatusCode::NOT_FOUND,
    )
    .await;
    let ack = format!("{handoff}/receipt");
    checked(
        api.call("another-agent", Method::PUT, &ack, None).await,
        StatusCode::NOT_FOUND,
    )
    .await;
    let first = checked(
        api.call("editorial-specialist", Method::PUT, &ack, None)
            .await,
        StatusCode::OK,
    )
    .await;
    let repeated = checked(
        api.call("editorial-specialist", Method::PUT, &ack, None)
            .await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(first, repeated);

    let edit_url = notes(chosen);
    let (a, b) = tokio::join!(
        api.call(
            "dolphin",
            Method::PUT,
            &edit_url,
            body("Second revision A.", Some(1))
        ),
        api.call(
            "dolphin",
            Method::PUT,
            &edit_url,
            body("Second revision B.", Some(1))
        )
    );
    let mut codes = [a.status(), b.status()];
    codes.sort();
    assert_eq!(codes, [StatusCode::OK, StatusCode::CONFLICT]);
    checked(
        api.call("editorial-specialist", Method::GET, &handoff, None)
            .await,
        StatusCode::CONFLICT,
    )
    .await;
    checked(
        api.call("editorial-specialist", Method::PUT, &ack, None)
            .await,
        StatusCode::CONFLICT,
    )
    .await;
    let history = format!("{edit_url}/revisions/1");
    assert_eq!(
        checked(
            api.call("dolphin", Method::GET, &history, None).await,
            StatusCode::OK
        )
        .await["text"],
        original
    );
    checked(
        api.call("dolphin", Method::DELETE, &handoff, None).await,
        StatusCode::NO_CONTENT,
    )
    .await;
    checked(
        api.call("editorial-specialist", Method::PUT, &ack, None)
            .await,
        StatusCode::NOT_FOUND,
    )
    .await;
    checked(
        api.call("dolphin", Method::PUT, &format!("{space}/close"), None)
            .await,
        StatusCode::NO_CONTENT,
    )
    .await;
    checked(
        api.call(
            "dolphin",
            Method::PUT,
            &edit_url,
            body("Third revision.", Some(2)),
        )
        .await,
        StatusCode::CONFLICT,
    )
    .await;
    checked(
        api.call("dolphin", Method::DELETE, &edit_url, None).await,
        StatusCode::NO_CONTENT,
    )
    .await;
    checked(
        api.call("dolphin", Method::GET, &history, None).await,
        StatusCode::NOT_FOUND,
    )
    .await;
    let after_withdrawal = checked(
        api.call("dolphin", Method::GET, &snapshot, None).await,
        StatusCode::OK,
    )
    .await;
    assert_eq!(after_withdrawal["entries"].as_array().unwrap().len(), 2);
    service.stop().await;
    harness.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires disposable PostgreSQL and the approved local Herd pilot fixture"]
async fn herd_dolphin_handoff_through_real_consumer_process() {
    use std::{fs::OpenOptions, io::Write, os::unix::fs::OpenOptionsExt, process::Command};

    let script =
        std::env::var("HERD_DOLPHIN_EXCHANGE").expect("point to Herd's reviewed local consumer");
    let session =
        std::env::var("HERD_DOLPHIN_SESSION").expect("point to the approved synthetic rehearsal");
    let harness = Harness::new().await;
    std::fs::write(harness.dir.join("grants.toml"), GRANTS).unwrap();
    let service = harness.start().await;
    let private_token = |name| {
        let path = harness.dir.join(format!("{name}.token"));
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&path)
            .unwrap()
            .write_all(harness.signer.token(name).as_bytes())
            .unwrap();
        path
    };
    let dolphin = private_token("dolphin");
    let specialist = private_token("editorial-specialist");
    let output = Command::new("python3")
        .arg(script)
        .arg("--directory")
        .arg(session)
        .arg("--url")
        .arg(&service.base)
        .arg("--dolphin-token")
        .arg(dolphin)
        .arg("--specialist-token")
        .arg(specialist)
        .output()
        .unwrap();
    service.stop().await;
    harness.finish().await;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let proof: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(proof["entries"], 1);
    assert_eq!(proof["privateNoteDenied"], true);
    assert_eq!(proof["receiptReplay"], true);
    assert_eq!(proof["revocationChecked"], true);
    println!("Connected Herd Dolphin memory exchange: {proof}");
}
