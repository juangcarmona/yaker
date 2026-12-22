//! Test support: a signer, a fake embeddings endpoint and a service started against a
//! database of its own.

#![allow(dead_code)]

use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering},
    },
    time::Duration,
};

use axum::{Json, Router, extract::State, http::StatusCode, response::IntoResponse, routing::post};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{EncodingKey, Header, encode};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection};

pub const ISSUER: &str = "https://issuer.test";
pub const AUDIENCE: &str = "yaker";
pub const MODEL: &str = "bow-test";
pub const DIMENSIONS: usize = 64;

pub fn database_url() -> String {
    std::env::var("DATABASE_URL").expect("set DATABASE_URL to a PostgreSQL server with pgvector")
}

// ----- Tokens -----

pub struct Signer {
    key: EncodingKey,
    kid: String,
    pub jwks: Value,
}

impl Signer {
    pub fn new(kid: &str) -> Self {
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let pair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let x = URL_SAFE_NO_PAD.encode(pair.public_key().as_ref());
        Self {
            key: EncodingKey::from_ed_der(pkcs8.as_ref()),
            kid: kid.to_string(),
            jwks: json!({
                "keys": [{ "kty": "OKP", "crv": "Ed25519", "x": x, "kid": kid, "alg": "EdDSA", "use": "sig" }]
            }),
        }
    }

    pub fn token(&self, client: &str) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let claims = json!({ "iss": ISSUER, "aud": AUDIENCE, "sub": client, "exp": now + 600 });
        let mut header = Header::new(jsonwebtoken::Algorithm::EdDSA);
        header.kid = Some(self.kid.clone());
        encode(&header, &claims, &self.key).unwrap()
    }
}

// ----- Fake embeddings endpoint -----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Normal = 0,
    /// Replies 503, as an endpoint that is down or overloaded.
    Down = 1,
    /// Replies with vectors one dimension longer than configured.
    WrongDims = 2,
    /// Replies in the name of another model.
    WrongModel = 3,
    /// Replies 400, as an endpoint that refuses the input.
    Reject = 4,
}

struct FakeState {
    mode: AtomicU8,
    hold: AtomicBool,
    calls: AtomicUsize,
    dims: AtomicUsize,
    max_request_words: AtomicUsize,
}

/// Answers `POST /v1/embeddings` with bag-of-words vectors, so that shared words mean similarity.
pub struct FakeEmbeddings {
    pub base_url: String,
    state: Arc<FakeState>,
}

impl FakeEmbeddings {
    pub async fn start() -> Self {
        let state = Arc::new(FakeState {
            mode: AtomicU8::new(Mode::Normal as u8),
            hold: AtomicBool::new(false),
            calls: AtomicUsize::new(0),
            dims: AtomicUsize::new(DIMENSIONS),
            max_request_words: AtomicUsize::new(usize::MAX),
        });
        let app = Router::new()
            .route("/v1/embeddings", post(embed))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address: SocketAddr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self {
            base_url: format!("http://{address}/v1"),
            state,
        }
    }

    pub fn set_mode(&self, mode: Mode) {
        self.state.mode.store(mode as u8, Ordering::SeqCst);
    }

    pub fn set_dimensions(&self, dims: usize) {
        self.state.dims.store(dims, Ordering::SeqCst);
    }

    /// Simulates an aggregate provider request budget without a tokenizer or model.
    pub fn set_max_request_words(&self, max_words: usize) {
        self.state
            .max_request_words
            .store(max_words, Ordering::SeqCst);
    }

    /// While held, requests wait before they are answered.
    pub fn hold(&self, hold: bool) {
        self.state.hold.store(hold, Ordering::SeqCst);
    }

    pub fn calls(&self) -> usize {
        self.state.calls.load(Ordering::SeqCst)
    }
}

async fn embed(State(state): State<Arc<FakeState>>, Json(body): Json<Value>) -> impl IntoResponse {
    state.calls.fetch_add(1, Ordering::SeqCst);
    while state.hold.load(Ordering::SeqCst) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let mode = state.mode.load(Ordering::SeqCst);
    if mode == Mode::Down as u8 {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({}))).into_response();
    }
    if mode == Mode::Reject as u8 {
        return (StatusCode::BAD_REQUEST, Json(json!({}))).into_response();
    }
    let mut dims = state.dims.load(Ordering::SeqCst);
    if mode == Mode::WrongDims as u8 {
        dims += 1;
    }
    let model = if mode == Mode::WrongModel as u8 {
        "another-model"
    } else {
        body["model"].as_str().unwrap_or(MODEL)
    };
    let inputs: Vec<String> = body["input"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let words: usize = inputs
        .iter()
        .map(|text| text.split_whitespace().count())
        .sum();
    if words > state.max_request_words.load(Ordering::SeqCst) {
        return (StatusCode::BAD_REQUEST, Json(json!({}))).into_response();
    }
    let data: Vec<Value> = inputs
        .iter()
        .enumerate()
        .map(|(i, text)| json!({ "object": "embedding", "index": i, "embedding": bag_of_words(text, dims) }))
        .collect();
    Json(json!({ "object": "list", "model": model, "data": data })).into_response()
}

fn bag_of_words(text: &str, dims: usize) -> Vec<f32> {
    let mut vector = vec![0.0f32; dims];
    vector[0] = 0.01;
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in word.to_lowercase().bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        vector[(hash % dims as u64) as usize] += 1.0;
    }
    vector
}

// ----- Harness -----

const GRANTS: &str = r#"
[[clients]]
id = "writer-a"
consumer = "app-a"
[[clients.grants]]
domain = "docs"
actions = ["read", "write"]

[[clients]]
id = "reader-a"
consumer = "app-a"
[[clients.grants]]
domain = "docs"
actions = ["read"]

[[clients]]
id = "writer-b"
consumer = "app-b"
[[clients.grants]]
domain = "docs"
actions = ["read", "write"]
"#;

/// A database, files and fake endpoint that one or more service runs share.
pub struct Harness {
    pub database: String,
    pub dir: PathBuf,
    pub signer: Signer,
    pub fake: FakeEmbeddings,
    pub vars: HashMap<String, String>,
    created: Vec<String>,
}

impl Harness {
    pub async fn new() -> Self {
        let id = uuid::Uuid::new_v4().simple().to_string();
        let database = format!("yaker_t_{id}");
        admin(&format!("CREATE DATABASE {database}")).await;

        let dir = std::env::temp_dir().join(format!("yaker-test-{id}"));
        std::fs::create_dir_all(&dir).unwrap();
        let signer = Signer::new("test-key");
        std::fs::write(dir.join("jwks.json"), signer.jwks.to_string()).unwrap();
        std::fs::write(dir.join("grants.toml"), GRANTS).unwrap();
        let fake = FakeEmbeddings::start().await;

        let mut vars = HashMap::new();
        for (name, value) in [
            ("YAKER_BIND", "127.0.0.1:0".to_string()),
            ("YAKER_DATABASE_URL", database_url_for(&database)),
            ("YAKER_DATABASE_MAX_CONNECTIONS", "4".to_string()),
            ("YAKER_AUTH_ISSUER", ISSUER.to_string()),
            ("YAKER_AUTH_AUDIENCE", AUDIENCE.to_string()),
            (
                "YAKER_AUTH_JWKS_FILE",
                dir.join("jwks.json").display().to_string(),
            ),
            (
                "YAKER_GRANTS_FILE",
                dir.join("grants.toml").display().to_string(),
            ),
            ("YAKER_EMBEDDINGS_BASE_URL", fake.base_url.clone()),
            ("YAKER_EMBEDDINGS_MODEL", MODEL.to_string()),
            ("YAKER_EMBEDDINGS_PROFILE", "bow-64".to_string()),
            ("YAKER_EMBEDDINGS_DIMENSIONS", DIMENSIONS.to_string()),
            ("YAKER_EMBEDDINGS_TIMEOUT", "5s".to_string()),
            ("YAKER_SEARCH_EMBEDDING_TIMEOUT", "2s".to_string()),
            ("YAKER_INDEX_POLL_INTERVAL", "100ms".to_string()),
            (
                "YAKER_WITHDRAWAL_JOURNAL",
                dir.join("withdrawals.jsonl").display().to_string(),
            ),
        ] {
            vars.insert(name.to_string(), value);
        }
        Self {
            database: database.clone(),
            dir,
            signer,
            fake,
            vars,
            created: vec![database],
        }
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.vars.insert(name.to_string(), value.to_string());
    }

    pub fn config(&self) -> yaker::config::Config {
        yaker::config::Config::from_lookup(|name| self.vars.get(name).cloned())
            .expect("test settings are valid")
    }

    pub async fn start(&self) -> Service {
        self.try_start().await.expect("service starts")
    }

    pub async fn try_start(&self) -> anyhow::Result<Service> {
        let running = yaker::start(self.config()).await?;
        Ok(Service {
            base: format!("http://{}", running.address),
            running,
            http: reqwest::Client::new(),
            tokens: HashMap::from(
                ["writer-a", "reader-a", "writer-b", "stranger"]
                    .map(|c| (c.to_string(), self.signer.token(c))),
            ),
        })
    }

    /// Copies the database as a backup would, while no service is connected to it.
    pub async fn backup(&mut self) -> String {
        let copy = format!("{}_backup", self.database);
        let mut last_error = None;
        for _ in 0..50 {
            match try_admin(&format!(
                "CREATE DATABASE {copy} TEMPLATE {}",
                self.database
            ))
            .await
            {
                Ok(()) => {
                    self.created.push(copy.clone());
                    return copy;
                }
                Err(err) => {
                    last_error = Some(err);
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
        panic!("cannot copy the database: {last_error:?}");
    }

    /// Points the service at another database, as an operator restoring a backup would.
    pub fn use_database(&mut self, database: &str) {
        self.set("YAKER_DATABASE_URL", &database_url_for(database));
    }

    pub async fn db(&self) -> PgConnection {
        PgConnection::connect(&self.vars["YAKER_DATABASE_URL"])
            .await
            .unwrap()
    }

    pub async fn finish(self) {
        for database in &self.created {
            let _ = try_admin(&format!("DROP DATABASE IF EXISTS {database} WITH (FORCE)")).await;
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn database_url_for(database: &str) -> String {
    let mut url = reqwest::Url::parse(&database_url()).unwrap();
    url.set_path(&format!("/{database}"));
    url.to_string()
}

async fn admin(sql: &str) {
    try_admin(sql).await.unwrap();
}

async fn try_admin(sql: &str) -> Result<(), sqlx::Error> {
    let mut conn = PgConnection::connect(&database_url()).await?;
    sqlx::raw_sql(sql).execute(&mut conn).await?;
    conn.close().await
}

// ----- Client -----

pub struct Service {
    pub running: yaker::Running,
    pub base: String,
    http: reqwest::Client,
    tokens: HashMap<String, String>,
}

pub struct Reply {
    pub status: StatusCode,
    pub body: Value,
    pub headers: reqwest::header::HeaderMap,
}

impl Reply {
    pub fn code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or("")
    }
}

impl Service {
    pub async fn stop(self) {
        self.running.stop().await;
    }

    async fn send(&self, request: reqwest::RequestBuilder, client: Option<&str>) -> Reply {
        let request = match client {
            Some(client) => request.bearer_auth(&self.tokens[client]),
            None => request,
        };
        let response = request.send().await.unwrap();
        let status = StatusCode::from_u16(response.status().as_u16()).unwrap();
        let headers = response.headers().clone();
        let bytes = response.bytes().await.unwrap();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        Reply {
            status,
            body,
            headers,
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    pub async fn put_json(&self, client: Option<&str>, key: &str, body: &Value) -> Reply {
        self.put_bytes(client, key, serde_json::to_vec(body).unwrap())
            .await
    }

    pub async fn put_bytes(&self, client: Option<&str>, key: &str, body: Vec<u8>) -> Reply {
        let request = self
            .http
            .put(self.url(&format!("/v1/domains/docs/sources/{key}")))
            .header("content-type", "application/json")
            .body(body);
        self.send(request, client).await
    }

    pub async fn publish(
        &self,
        client: &str,
        key: &str,
        revision: &str,
        text: &str,
        expected: Option<&str>,
    ) -> Reply {
        let body = json!({
            "revision": revision,
            "mediaType": "text/markdown",
            "text": text,
            "reference": format!("https://docs.test/{key}#{revision}"),
            "expectedRevision": expected,
        });
        self.put_json(Some(client), key, &body).await
    }

    pub async fn operation(&self, client: &str, id: &str) -> Reply {
        let request = self
            .http
            .get(self.url(&format!("/v1/domains/docs/operations/{id}")));
        self.send(request, Some(client)).await
    }

    /// Polls the operation until it leaves the pending state.
    pub async fn settle(&self, client: &str, id: &str) -> Value {
        for _ in 0..300 {
            let reply = self.operation(client, id).await;
            assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
            if reply.body["state"] != "pending" {
                return reply.body;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("operation {id} stayed pending");
    }

    /// Publishes and waits for the outcome, returning the final operation.
    pub async fn publish_and_settle(
        &self,
        client: &str,
        key: &str,
        revision: &str,
        text: &str,
        expected: Option<&str>,
    ) -> Value {
        let reply = self.publish(client, key, revision, text, expected).await;
        assert_eq!(reply.status, StatusCode::ACCEPTED, "{}", reply.body);
        self.settle(client, reply.body["id"].as_str().unwrap())
            .await
    }

    pub async fn withdraw(&self, client: &str, key: &str, expected: &str) -> Reply {
        let request = self.http.delete(self.url(&format!(
            "/v1/domains/docs/sources/{key}?expectedRevision={expected}"
        )));
        self.send(request, Some(client)).await
    }

    pub async fn search_body(&self, client: Option<&str>, body: &Value) -> Reply {
        self.request(
            client,
            reqwest::Method::POST,
            "/v1/domains/docs/search",
            Some(body),
        )
        .await
    }

    pub async fn request(
        &self,
        client: Option<&str>,
        method: reqwest::Method,
        path: &str,
        body: Option<&Value>,
    ) -> Reply {
        let mut request = self.http.request(method, self.url(path));
        if let Some(body) = body {
            request = request.json(body);
        }
        self.send(request, client).await
    }

    pub async fn search(&self, client: &str, query: &str, mode: &str) -> Reply {
        self.search_body(Some(client), &json!({ "query": query, "mode": mode }))
            .await
    }

    /// The source keys and revisions of a successful search, in result order.
    pub async fn hits(&self, client: &str, query: &str, mode: &str) -> Vec<(String, String)> {
        let reply = self.search(client, query, mode).await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.body["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["sourceKey"].as_str().unwrap().to_string(),
                    r["revision"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    }
}
