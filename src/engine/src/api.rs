//! The HTTP interface: routes, input validation and responses.

use std::sync::Arc;

use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{Path, Query, State, rejection::PathRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header::LOCATION},
    middleware,
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::{
    Engine,
    auth::{Action, Caller},
    embeddings::{EmbedError, RouteState},
    error::{ApiError, request_context},
    source::{self, MediaType},
    store::{Expected, Publication, PublishOutcome, ScopeRef, SearchHit},
};

/// Room for JSON escaping of the largest accepted text plus the other fields.
const BODY_SLACK: usize = 64 * 1024;
const JSON_ESCAPE_FACTOR: usize = 6;

type ApiResult = Result<Response, ApiError>;

pub fn router(engine: Arc<Engine>) -> Router {
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .route(
            "/v1/domains/{domain}/sources/{*key}",
            put(publish).delete(withdraw),
        )
        .route("/v1/domains/{domain}/operations/{id}", get(operation))
        .route("/v1/domains/{domain}/search", post(search))
        .fallback(|| async { ApiError::not_found() })
        .with_state(engine)
        .layer(middleware::from_fn(request_context))
        .layer(middleware::from_fn(crate::telemetry::http_request))
}

async fn live() -> Response {
    Json(json!({ "status": "live" })).into_response()
}

async fn ready(State(engine): State<Arc<Engine>>) -> ApiResult {
    if engine.store.ping().await {
        Ok(Json(json!({ "status": "ready" })).into_response())
    } else {
        Err(ApiError::unavailable(
            "storage_unavailable",
            "YAKER cannot reach its database.",
        ))
    }
}

fn path<T>(extracted: Result<Path<T>, PathRejection>) -> Result<T, ApiError> {
    extracted
        .map(|Path(value)| value)
        .map_err(|_| ApiError::bad_request("invalid_path", "The request path is not valid."))
}

async fn read_body(body: Body, limit: usize) -> Result<Bytes, ApiError> {
    axum::body::to_bytes(body, limit).await.map_err(|err| {
        let too_large = std::error::Error::source(&err)
            .is_some_and(|cause| cause.is::<http_body_util::LengthLimitError>());
        if too_large {
            ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "source_too_large",
                "The request body is larger than YAKER accepts.",
            )
        } else {
            ApiError::bad_request("invalid_body", "The request body could not be read.")
        }
    })
}

fn json_object(bytes: &[u8]) -> Result<Map<String, Value>, ApiError> {
    if std::str::from_utf8(bytes).is_err() {
        return Err(ApiError::unprocessable(
            "invalid_utf8",
            "The request body is not valid UTF-8.",
        ));
    }
    match serde_json::from_slice::<Value>(bytes) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err(ApiError::bad_request(
            "invalid_json",
            "The request body must be a JSON object.",
        )),
    }
}

fn optional_string<'a>(
    body: &'a Map<String, Value>,
    field: &str,
    code: &'static str,
) -> Result<Option<&'a str>, ApiError> {
    match body.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(ApiError::unprocessable(
            code,
            format!("The field {field} must be a string."),
        )),
    }
}

fn scope<'a>(caller: &'a Caller, domain: &'a str) -> ScopeRef<'a> {
    ScopeRef {
        consumer: &caller.consumer,
        domain,
    }
}

// ----- Publication -----

async fn publish(
    State(engine): State<Arc<Engine>>,
    params: Result<Path<(String, String)>, PathRejection>,
    headers: HeaderMap,
    body: Body,
) -> ApiResult {
    let (domain, key) = path(params)?;
    let caller = engine
        .auth
        .authorize(&headers, &domain, Action::Write)
        .await?;
    let limits = &engine.config.limits;
    let largest = limits
        .max_bytes_text_plain
        .max(limits.max_bytes_text_markdown);
    let bytes = read_body(body, largest * JSON_ESCAPE_FACTOR + BODY_SLACK).await?;
    let body = json_object(&bytes)?;

    let media = match optional_string(&body, "mediaType", "unsupported_media_type")? {
        None => {
            return Err(ApiError::unprocessable(
                "media_type_required",
                "Send mediaType as text/plain or text/markdown.",
            ));
        }
        Some(value) => MediaType::parse(value).ok_or_else(|| {
            ApiError::new(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "unsupported_media_type",
                "YAKER accepts text/plain and text/markdown in UTF-8 only.",
            )
        })?,
    };
    let text = optional_string(&body, "text", "text_required")?
        .ok_or_else(|| ApiError::unprocessable("text_required", "Send the source text."))?;
    let max_bytes = engine.config.max_bytes(media);
    if text.len() > max_bytes {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "source_too_large",
            format!(
                "The text is {} bytes; the limit for {} is {max_bytes} bytes.",
                text.len(),
                media.as_str()
            ),
        ));
    }
    if text.trim().is_empty() {
        return Err(ApiError::unprocessable("blank_text", "The text is blank."));
    }
    if text.contains('\0') {
        return Err(ApiError::unprocessable(
            "invalid_text",
            "The text contains NUL characters.",
        ));
    }
    if !source::valid_source_key(&key) {
        return Err(ApiError::unprocessable(
            "invalid_source_key",
            "The source key must be printable text of at most 512 bytes.",
        ));
    }
    let revision = optional_string(&body, "revision", "invalid_revision")?
        .filter(|r| source::valid_revision(r))
        .ok_or_else(|| {
            ApiError::unprocessable(
                "invalid_revision",
                "Send a revision name of printable text and at most 128 bytes.",
            )
        })?;
    let reference = optional_string(&body, "reference", "invalid_reference")?;
    if reference.is_some_and(|r| !source::valid_reference(r)) {
        return Err(ApiError::unprocessable(
            "invalid_reference",
            "The reference must be printable text of at most 2048 bytes.",
        ));
    }
    let expected = match body.get("expectedRevision") {
        None => {
            return Err(ApiError::unprocessable(
                "precondition_required",
                "Send expectedRevision: null to create the source, or the current revision to replace it.",
            ));
        }
        Some(Value::Null) => Expected::CreateOnly,
        Some(Value::String(r)) => Expected::Revision(r.clone()),
        Some(_) => {
            return Err(ApiError::unprocessable(
                "precondition_required",
                "expectedRevision must be null or a revision name.",
            ));
        }
    };

    let publication = Publication {
        source_key: &key,
        revision,
        media,
        reference,
        text,
        expected,
    };
    let outcome = engine
        .store
        .publish(
            scope(&caller, &domain),
            &publication,
            limits.max_pending_per_scope,
        )
        .await?;
    match outcome {
        PublishOutcome::Accepted(view) => {
            engine.work.notify_one();
            let location = format!("/v1/domains/{domain}/operations/{}", view.id);
            let mut response = (StatusCode::ACCEPTED, Json(view)).into_response();
            if let Ok(value) = HeaderValue::from_str(&location) {
                response.headers_mut().insert(LOCATION, value);
            }
            Ok(response)
        }
        PublishOutcome::Existing(view) => Ok((StatusCode::OK, Json(view)).into_response()),
    }
}

async fn operation(
    State(engine): State<Arc<Engine>>,
    params: Result<Path<(String, String)>, PathRejection>,
    headers: HeaderMap,
) -> ApiResult {
    let (domain, id) = path(params)?;
    let caller = engine
        .auth
        .authorize(&headers, &domain, Action::Write)
        .await?;
    let id = Uuid::parse_str(&id).map_err(|_| ApiError::not_found())?;
    match engine.store.operation(scope(&caller, &domain), id).await? {
        Some(view) => Ok(Json(view).into_response()),
        None => Err(ApiError::not_found()),
    }
}

// ----- Withdrawal -----

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WithdrawQuery {
    expected_revision: Option<String>,
}

async fn withdraw(
    State(engine): State<Arc<Engine>>,
    params: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<WithdrawQuery>, axum::extract::rejection::QueryRejection>,
    headers: HeaderMap,
) -> ApiResult {
    let (domain, key) = path(params)?;
    let caller = engine
        .auth
        .authorize(&headers, &domain, Action::Write)
        .await?;
    let expected = query
        .ok()
        .and_then(|Query(q)| q.expected_revision)
        .filter(|r| source::valid_revision(r))
        .ok_or_else(|| {
            ApiError::unprocessable(
                "precondition_required",
                "Send ?expectedRevision= with the revision you intend to withdraw.",
            )
        })?;
    if !source::valid_source_key(&key) {
        return Err(ApiError::unprocessable(
            "invalid_source_key",
            "The source key must be printable text of at most 512 bytes.",
        ));
    }
    engine
        .store
        .withdraw(scope(&caller, &domain), &key, &expected, &engine.journal)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

// ----- Search -----

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Text,
    Semantic,
}

async fn search(
    State(engine): State<Arc<Engine>>,
    params: Result<Path<String>, PathRejection>,
    headers: HeaderMap,
    body: Body,
) -> ApiResult {
    let domain = path(params)?;
    let caller = engine
        .auth
        .authorize(&headers, &domain, Action::Read)
        .await?;
    let limits = &engine.config.limits;
    let bytes = read_body(
        body,
        limits.max_query_chars * 4 * JSON_ESCAPE_FACTOR + BODY_SLACK,
    )
    .await?;
    let body = json_object(&bytes)?;

    let query = optional_string(&body, "query", "invalid_query")?
        .filter(|q| !q.trim().is_empty())
        .ok_or_else(|| {
            ApiError::unprocessable("invalid_query", "Send a query that is not blank.")
        })?;
    let chars = query.chars().count();
    if chars > limits.max_query_chars {
        return Err(ApiError::unprocessable(
            "invalid_query",
            format!(
                "The query has {chars} characters; the limit is {}.",
                limits.max_query_chars
            ),
        ));
    }
    let mode = match optional_string(&body, "mode", "invalid_mode")? {
        Some("text") => Mode::Text,
        Some("semantic") => Mode::Semantic,
        _ => {
            return Err(ApiError::unprocessable(
                "invalid_mode",
                "Send mode as text or semantic.",
            ));
        }
    };
    let limit = match body.get("limit") {
        None | Some(Value::Null) => limits.default_results,
        Some(value) => value
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| (1..=limits.max_results).contains(n))
            .ok_or_else(|| {
                ApiError::unprocessable(
                    "invalid_limit",
                    format!(
                        "limit must be a whole number from 1 to {}.",
                        limits.max_results
                    ),
                )
            })?,
    };

    let results = match engine.store.find_scope(scope(&caller, &domain)).await? {
        None => Vec::new(),
        Some(scope_id) => match mode {
            Mode::Text => engine.store.search_text(scope_id, query, limit).await?,
            Mode::Semantic => semantic(&engine, scope_id, query, limit).await?,
        },
    };
    Ok(Json(json!({ "results": results })).into_response())
}

async fn semantic(
    engine: &Engine,
    scope_id: i64,
    query: &str,
    limit: usize,
) -> Result<Vec<SearchHit>, ApiError> {
    let Some(generation) = engine.store.active_generation(scope_id).await? else {
        return Ok(Vec::new());
    };
    if generation.profile != engine.profile.profile
        || generation.dimensions != engine.profile.dimensions
    {
        return Err(ApiError::unavailable(
            "semantic_index_rebuilding",
            "The semantic index is being rebuilt for a new embedding profile. Text search is available.",
        ));
    }
    if engine.embedder.route_state() == RouteState::Changed {
        return Err(route_changed());
    }
    let vector = match engine.embedder.query(query).await {
        Ok(vector) => vector,
        Err(EmbedError::Unavailable { .. } | EmbedError::RouteFault(_)) => {
            return Err(ApiError::unavailable(
                "embeddings_unavailable",
                "The embeddings service is unavailable. Text search still works.",
            ));
        }
        Err(EmbedError::InputRejected(_)) => {
            return Err(ApiError::unprocessable(
                "query_rejected",
                "The embeddings service rejected this query.",
            ));
        }
        Err(EmbedError::Incompatible(reason)) => {
            tracing::error!(%reason, "query embedding does not match the profile");
            engine.embedder.set_route_state(RouteState::Changed);
            return Err(route_changed());
        }
    };
    engine
        .store
        .search_semantic(scope_id, &generation, &vector, limit)
        .await
}

fn route_changed() -> ApiError {
    ApiError::unavailable(
        "embedding_incompatible",
        "The embeddings service no longer matches the configured profile. Semantic search is paused; text search still works.",
    )
}
