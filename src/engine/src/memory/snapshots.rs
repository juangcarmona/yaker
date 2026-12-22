//! Bounded snapshot pagination and exact text recall for private spaces.
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};

use super::*;

pub(super) fn routes() -> Router<Arc<Engine>> {
    Router::new()
        .route("/v1/memory/spaces/{space}/snapshots", post(create))
        .route("/v1/memory/spaces/{space}/snapshots/{snapshot}", get(page))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewSnapshot {
    query: Option<String>,
}

async fn create(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path(space): Path<Uuid>,
    Json(new): Json<NewSnapshot>,
) -> Result<(StatusCode, Json<serde_json::Value>)> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    if new
        .query
        .as_ref()
        .is_some_and(|query| query.trim().is_empty() || query.len() > 256 || query.contains('\0'))
    {
        return Err(invalid());
    }
    let snapshot = Uuid::new_v4();
    let mut tx = engine.store.pool().begin().await?;
    owned(&mut tx, &caller, space).await?;
    sqlx::query(
        "DELETE FROM memory_snapshot WHERE space_id = $1 AND expires_at <= clock_timestamp()",
    )
    .bind(space)
    .execute(&mut *tx)
    .await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM memory_snapshot WHERE space_id = $1")
        .bind(space)
        .fetch_one(&mut *tx)
        .await?;
    if count >= 16 {
        return Err(full());
    }
    sqlx::query("INSERT INTO memory_snapshot (space_id, id, expires_at) VALUES ($1, $2, clock_timestamp() + interval '10 minutes')")
        .bind(space).bind(snapshot).execute(&mut *tx).await?;
    sqlx::query(
        "INSERT INTO memory_snapshot_entry (space_id, snapshot_id, ordinal, entry_id, revision)
        SELECT e.space_id, $2, row_number() OVER (ORDER BY e.id)::integer, e.id, e.revision
        FROM memory_entry e JOIN memory_revision r
        ON (r.space_id, r.entry_id, r.revision) = (e.space_id, e.id, e.revision)
        WHERE e.space_id = $1 AND NOT e.withdrawn
        AND ($3::text IS NULL OR to_tsvector('simple', r.body) @@ plainto_tsquery('simple', $3))",
    )
    .bind(space)
    .bind(snapshot)
    .bind(new.query)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": snapshot })),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PageQuery {
    #[serde(default)]
    after: i32,
    limit: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    entries: Vec<Entry>,
    next_after: Option<i32>,
}

async fn page(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, snapshot)): Path<(Uuid, Uuid)>,
    Query(query): Query<PageQuery>,
) -> Result<Json<Page>> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    let limit = query.limit.unwrap_or(8);
    if !(0..=128).contains(&query.after) || !(1..=16).contains(&limit) {
        return Err(invalid());
    }
    let mut tx = engine.store.pool().begin().await?;
    owned(&mut tx, &caller, space).await?;
    let available: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM memory_snapshot
        WHERE space_id = $1 AND id = $2 AND expires_at > clock_timestamp())",
    )
    .bind(space)
    .bind(snapshot)
    .fetch_one(&mut *tx)
    .await?;
    if !available {
        return Err(ApiError::not_found());
    }
    let mut rows: Vec<(i32, Uuid, i32, String)> = sqlx::query_as("SELECT p.ordinal, p.entry_id, p.revision, r.body
        FROM memory_snapshot_entry p JOIN memory_entry e ON (e.space_id, e.id) = (p.space_id, p.entry_id)
        JOIN memory_revision r ON (r.space_id, r.entry_id, r.revision) = (p.space_id, p.entry_id, p.revision)
        WHERE p.space_id = $1 AND p.snapshot_id = $2 AND p.ordinal > $3 AND NOT e.withdrawn
        ORDER BY p.ordinal LIMIT $4")
        .bind(space).bind(snapshot).bind(query.after).bind(limit + 1).fetch_all(&mut *tx).await?;
    let next_after = if rows.len() > limit as usize {
        rows.pop();
        rows.last().map(|row| row.0)
    } else {
        None
    };
    tx.commit().await?;
    Ok(Json(Page {
        entries: rows
            .into_iter()
            .map(|(_, id, revision, text)| Entry { id, revision, text })
            .collect(),
        next_after,
    }))
}
