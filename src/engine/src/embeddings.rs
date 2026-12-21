//! Client for the operator-configured OpenAI-compatible embeddings endpoint.

use std::{
    sync::atomic::{AtomicU8, Ordering},
    time::Duration,
};

use opentelemetry::{
    KeyValue,
    trace::{FutureExt, TraceContextExt},
};
use reqwest::{StatusCode, Url, header::RETRY_AFTER};
use serde_json::Value;

use crate::config::EmbeddingsConfig;

/// Fixed inputs that are embedded when a profile is first seen and on every route check.
pub const PROBE_DOCUMENT: &str = "Returns are accepted within 30 days when the item is unused.";
pub const PROBE_QUERY: &str = "how long do I have to send an item back";

/// Probe vectors this close to the recorded ones show that the route still encodes the same way.
pub const PROBE_MIN_SIMILARITY: f32 = 0.99;

const MAX_JOB_RETRIES: u32 = 2;
const MAX_RETRY_WAIT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EmbedError {
    #[error("the embeddings endpoint is unavailable")]
    Unavailable { retry_after: Option<Duration> },
    #[error("the embeddings endpoint rejected the input: {0}")]
    InputRejected(String),
    #[error("the embeddings route is misconfigured: {0}")]
    RouteFault(String),
    #[error("the embeddings reply is incompatible with the profile: {0}")]
    Incompatible(String),
}

/// Whether the route still matches the vectors recorded for the configured profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RouteState {
    Unverified = 0,
    Verified = 1,
    Changed = 2,
}

pub struct Embedder {
    http: reqwest::Client,
    endpoint: Url,
    cfg: EmbeddingsConfig,
    route: AtomicU8,
}

impl Embedder {
    pub fn new(cfg: EmbeddingsConfig) -> anyhow::Result<Self> {
        let endpoint = Url::parse(&format!(
            "{}/embeddings",
            cfg.base_url.as_str().trim_end_matches('/')
        ))?;
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .build()?;
        Ok(Self {
            http,
            endpoint,
            cfg,
            route: AtomicU8::new(RouteState::Unverified as u8),
        })
    }

    pub fn config(&self) -> &EmbeddingsConfig {
        &self.cfg
    }

    pub fn route_state(&self) -> RouteState {
        match self.route.load(Ordering::Acquire) {
            1 => RouteState::Verified,
            2 => RouteState::Changed,
            _ => RouteState::Unverified,
        }
    }

    pub fn set_route_state(&self, state: RouteState) {
        self.route.store(state as u8, Ordering::Release);
    }

    /// Embeds passages in configured batches, retrying an unavailable endpoint twice per batch.
    pub async fn documents(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EmbedError> {
        let mut vectors = Vec::with_capacity(texts.len());
        for batch in texts.chunks(self.cfg.batch_size) {
            let inputs: Vec<String> = batch
                .iter()
                .map(|t| format!("{}{t}", self.cfg.document_prefix))
                .collect();
            let mut retries = 0;
            loop {
                match self.call(&inputs, self.cfg.timeout).await {
                    Ok(batch_vectors) => {
                        vectors.extend(batch_vectors);
                        break;
                    }
                    Err(EmbedError::Unavailable { retry_after }) if retries < MAX_JOB_RETRIES => {
                        retries += 1;
                        tokio::time::sleep(backoff(retries, retry_after)).await;
                    }
                    Err(err) => return Err(err),
                }
            }
        }
        Ok(vectors)
    }

    /// Embeds a search query once, within the interactive timeout.
    pub async fn query(&self, text: &str) -> Result<Vec<f32>, EmbedError> {
        let input = vec![format!("{}{text}", self.cfg.query_prefix)];
        let mut vectors = self.call(&input, self.cfg.search_timeout).await?;
        Ok(vectors.remove(0))
    }

    /// Embeds the fixed probe document and query in one request.
    pub async fn probe(&self) -> Result<(Vec<f32>, Vec<f32>), EmbedError> {
        let inputs = vec![
            format!("{}{PROBE_DOCUMENT}", self.cfg.document_prefix),
            format!("{}{PROBE_QUERY}", self.cfg.query_prefix),
        ];
        let mut vectors = self.call(&inputs, self.cfg.timeout).await?;
        let query = vectors.pop().unwrap_or_default();
        let document = vectors.pop().unwrap_or_default();
        Ok((document, query))
    }

    async fn call(
        &self,
        inputs: &[String],
        timeout: Duration,
    ) -> Result<Vec<Vec<f32>>, EmbedError> {
        let telemetry_context = crate::telemetry::embeddings_context();
        let mut telemetry_headers = reqwest::header::HeaderMap::new();
        crate::telemetry::inject_context(&telemetry_context, &mut telemetry_headers);
        let mut request = self
            .http
            .post(self.endpoint.clone())
            .headers(telemetry_headers)
            .timeout(timeout)
            .json(&serde_json::json!({ "model": self.cfg.model, "input": inputs }));
        if let Some(key) = &self.cfg.api_key {
            request = request.bearer_auth(key.expose());
        }

        let response = match request.send().with_context(telemetry_context.clone()).await {
            Ok(response) => {
                telemetry_context.span().set_attribute(KeyValue::new(
                    "http.response.status_code",
                    i64::from(response.status().as_u16()),
                ));
                telemetry_context.span().end();
                response
            }
            Err(err) => {
                telemetry_context
                    .span()
                    .set_attribute(KeyValue::new("error.type", "network"));
                telemetry_context.span().end();
                tracing::warn!(error = %without_url(&err), "embeddings request failed");
                return Err(EmbedError::Unavailable { retry_after: None });
            }
        };

        let status = response.status();
        if !status.is_success() {
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok())
                .map(Duration::from_secs);
            let error = classify(status, retry_after);
            if matches!(error, EmbedError::RouteFault(_)) {
                tracing::error!(
                    status = status.as_u16(),
                    "embeddings route refused the request"
                );
            }
            return Err(error);
        }

        let body = match response.bytes().await {
            Ok(body) => body,
            Err(err) => {
                tracing::warn!(error = %without_url(&err), "embeddings reply was interrupted");
                return Err(EmbedError::Unavailable { retry_after: None });
            }
        };
        validate_reply(&body, inputs.len(), &self.cfg)
    }
}

fn without_url(err: &reqwest::Error) -> String {
    let mut err = err.to_string();
    if let Some(pos) = err.find(" for url (") {
        err.truncate(pos);
    }
    err
}

fn classify(status: StatusCode, retry_after: Option<Duration>) -> EmbedError {
    match status.as_u16() {
        408 | 429 | 500..=599 => EmbedError::Unavailable { retry_after },
        400 | 413 | 422 => EmbedError::InputRejected(format!("status {}", status.as_u16())),
        _ => EmbedError::RouteFault(format!("status {}", status.as_u16())),
    }
}

fn backoff(retry: u32, retry_after: Option<Duration>) -> Duration {
    let exponential = Duration::from_millis(500 * 2u64.pow(retry - 1));
    let jitter = Duration::from_millis(fastrand::u64(0..250));
    (exponential + jitter)
        .max(retry_after.unwrap_or_default())
        .min(MAX_RETRY_WAIT)
}

/// Checks a successful reply against the profile and returns vectors in input order.
pub fn validate_reply(
    body: &[u8],
    inputs: usize,
    cfg: &EmbeddingsConfig,
) -> Result<Vec<Vec<f32>>, EmbedError> {
    let incompatible = |reason: &str| EmbedError::Incompatible(reason.to_string());
    let reply: Value =
        serde_json::from_slice(body).map_err(|_| incompatible("reply is not JSON"))?;

    let model = reply
        .get("model")
        .and_then(Value::as_str)
        .ok_or_else(|| incompatible("reply does not name its model"))?;
    if model != cfg.model && !cfg.model_aliases.iter().any(|alias| alias == model) {
        return Err(EmbedError::Incompatible(format!(
            "reply came from model {model}, expected {}",
            cfg.model
        )));
    }

    let data = reply
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| incompatible("reply has no data list"))?;
    if data.len() != inputs {
        return Err(EmbedError::Incompatible(format!(
            "reply has {} entries for {inputs} inputs",
            data.len()
        )));
    }

    let mut ordered: Vec<Option<Vec<f32>>> = vec![None; inputs];
    for entry in data {
        let index = entry
            .get("index")
            .and_then(Value::as_u64)
            .and_then(|i| usize::try_from(i).ok())
            .filter(|&i| i < inputs)
            .ok_or_else(|| incompatible("entry index is missing or out of range"))?;
        if ordered[index].is_some() {
            return Err(incompatible("entry index appears twice"));
        }
        let values = entry
            .get("embedding")
            .and_then(Value::as_array)
            .ok_or_else(|| incompatible("entry has no float array"))?;
        if values.len() != cfg.dimensions {
            return Err(EmbedError::Incompatible(format!(
                "vector has {} dimensions, the profile records {}",
                values.len(),
                cfg.dimensions
            )));
        }
        let mut vector = Vec::with_capacity(values.len());
        for value in values {
            let number = value
                .as_f64()
                .map(|n| n as f32)
                .filter(|n| n.is_finite())
                .ok_or_else(|| incompatible("vector holds a value that is not a finite number"))?;
            vector.push(number);
        }
        if vector.iter().all(|&n| n == 0.0) {
            return Err(incompatible("vector is all zeros"));
        }
        ordered[index] = Some(vector);
    }

    Ok(ordered.into_iter().map(Option::unwrap_or_default).collect())
}

/// Cosine similarity, or zero when either vector is empty or of a different length.
pub fn similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let (mut dot, mut na, mut nb) = (0.0f64, 0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) {
        dot += f64::from(*x) * f64::from(*y);
        na += f64::from(*x).powi(2);
        nb += f64::from(*y).powi(2);
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    (dot / (na.sqrt() * nb.sqrt())) as f32
}

/// The text form that pgvector accepts, such as `[0.1,0.2]`.
pub fn to_pgvector(vector: &[f32]) -> String {
    let mut out = String::with_capacity(vector.len() * 10 + 2);
    out.push('[');
    for (i, n) in vector.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&n.to_string());
    }
    out.push(']');
    out
}

pub fn from_pgvector(text: &str) -> Vec<f32> {
    text.trim_matches(|c| c == '[' || c == ']')
        .split(',')
        .filter_map(|n| n.trim().parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> EmbeddingsConfig {
        EmbeddingsConfig {
            base_url: Url::parse("http://localhost:4000/v1").unwrap(),
            api_key: None,
            model: "embed-a".to_string(),
            model_aliases: vec!["provider/embed-a".to_string()],
            profile: "embed-a:v1".to_string(),
            dimensions: 2,
            document_prefix: String::new(),
            query_prefix: String::new(),
            batch_size: 16,
            timeout: Duration::from_secs(5),
            search_timeout: Duration::from_secs(5),
        }
    }

    fn reply(model: &str, data: Value) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({ "model": model, "data": data })).unwrap()
    }

    #[test]
    fn replies_are_restored_to_input_order() {
        let body = reply(
            "embed-a",
            serde_json::json!([
                { "index": 1, "embedding": [0.0, 1.0] },
                { "index": 0, "embedding": [1.0, 0.0] }
            ]),
        );
        let vectors = validate_reply(&body, 2, &cfg()).unwrap();
        assert_eq!(vectors, vec![vec![1.0, 0.0], vec![0.0, 1.0]]);
    }

    #[test]
    fn mapped_aliases_are_accepted_and_other_models_are_refused() {
        let data = serde_json::json!([{ "index": 0, "embedding": [1.0, 0.0] }]);
        assert!(validate_reply(&reply("provider/embed-a", data.clone()), 1, &cfg()).is_ok());
        assert!(matches!(
            validate_reply(&reply("embed-b", data), 1, &cfg()),
            Err(EmbedError::Incompatible(_))
        ));
    }

    #[test]
    fn malformed_or_mismatched_entries_reject_the_whole_batch() {
        let cases = [
            serde_json::json!([{ "index": 0, "embedding": [1.0, 0.0, 0.5] }]),
            serde_json::json!([{ "index": 0, "embedding": [0.0, 0.0] }]),
            serde_json::json!([{ "index": 0, "embedding": [1e300, 1.0] }]),
            serde_json::json!([{ "index": 0, "embedding": "AAAA" }]),
            serde_json::json!([{ "index": 3, "embedding": [1.0, 0.0] }]),
            serde_json::json!([
                { "index": 0, "embedding": [1.0, 0.0] },
                { "index": 0, "embedding": [1.0, 0.0] }
            ]),
            serde_json::json!([]),
        ];
        for data in cases {
            let inputs = data.as_array().map_or(1, |d| d.len().max(1));
            assert!(
                matches!(
                    validate_reply(&reply("embed-a", data.clone()), inputs, &cfg()),
                    Err(EmbedError::Incompatible(_))
                ),
                "accepted {data}"
            );
        }
    }

    #[test]
    fn statuses_separate_outages_from_input_and_route_faults() {
        assert!(matches!(
            classify(StatusCode::TOO_MANY_REQUESTS, None),
            EmbedError::Unavailable { .. }
        ));
        assert!(matches!(
            classify(StatusCode::BAD_GATEWAY, None),
            EmbedError::Unavailable { .. }
        ));
        assert!(matches!(
            classify(StatusCode::PAYLOAD_TOO_LARGE, None),
            EmbedError::InputRejected(_)
        ));
        assert!(matches!(
            classify(StatusCode::UNAUTHORIZED, None),
            EmbedError::RouteFault(_)
        ));
        assert!(matches!(
            classify(StatusCode::NOT_FOUND, None),
            EmbedError::RouteFault(_)
        ));
    }

    #[test]
    fn retry_waits_honour_retry_after_within_the_cap() {
        assert!(backoff(1, Some(Duration::from_secs(4))) >= Duration::from_secs(4));
        assert_eq!(backoff(2, Some(Duration::from_secs(600))), MAX_RETRY_WAIT);
    }

    #[test]
    fn pgvector_text_round_trips() {
        let v = vec![0.25, -1.5, 3.0];
        assert_eq!(from_pgvector(&to_pgvector(&v)), v);
        assert!((similarity(&v, &v) - 1.0).abs() < 1e-6);
    }
}
