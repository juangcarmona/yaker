//! Opt-in private memory and exact, single-recipient handoffs. No legacy domain access.
use std::{collections::HashSet, sync::Arc};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post, put},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{Engine, auth::Caller, error::ApiError};

mod snapshots;

type Result<T> = std::result::Result<T, ApiError>;
type Tx<'a> = Transaction<'a, Postgres>;

pub fn routes() -> Router<Arc<Engine>> {
    Router::new()
        .route("/v1/memory/spaces", post(create_space))
        .route("/v1/memory/spaces/{space}/close", put(close))
        .route(
            "/v1/memory/spaces/{space}/entries/{entry}",
            get(current).put(write).delete(withdraw),
        )
        .route(
            "/v1/memory/spaces/{space}/entries/{entry}/revisions/{revision}",
            get(revision),
        )
        .route(
            "/v1/memory/spaces/{space}/handoffs/{handoff}",
            get(receive).put(seal).delete(revoke),
        )
        .route(
            "/v1/memory/spaces/{space}/handoffs/{handoff}/receipt",
            put(acknowledge),
        )
        .merge(snapshots::routes())
        .layer(DefaultBodyLimit::max(16 * 1024))
}

fn invalid() -> ApiError {
    ApiError::unprocessable(
        "invalid_memory",
        "Invalid memory purpose, lifetime, content or manifest.",
    )
}

fn stale() -> ApiError {
    ApiError::conflict(
        "stale_memory_revision",
        "The requested memory revision is no longer available for this operation.",
    )
}

fn full() -> ApiError {
    ApiError::conflict("memory_limit", "This space has reached a pilot limit.")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct NewSpace {
    purpose: String,
    expires_at: DateTime<Utc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Space {
    id: Uuid,
    purpose: String,
    expires_at: DateTime<Utc>,
}

async fn create_space(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Json(new): Json<NewSpace>,
) -> Result<(StatusCode, Json<Space>)> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    let now = Utc::now();
    if !matches!(new.purpose.as_str(), "agent" | "instance" | "session")
        || new.expires_at <= now
        || new.expires_at > now + chrono::Duration::days(30)
    {
        return Err(invalid());
    }
    let id = Uuid::new_v4();
    let mut tx = engine.store.pool().begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 9600))")
        .bind(format!("{}/{}", caller.consumer, caller.client))
        .execute(&mut *tx)
        .await?;
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM memory_space WHERE consumer = $1 AND owner_client = $2",
    )
    .bind(&caller.consumer)
    .bind(&caller.client)
    .fetch_one(&mut *tx)
    .await?;
    if count >= 64 {
        return Err(full());
    }
    sqlx::query("INSERT INTO memory_space (id, consumer, owner_client, purpose, expires_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(id).bind(caller.consumer).bind(caller.client).bind(&new.purpose).bind(new.expires_at).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(Space {
            id,
            purpose: new.purpose,
            expires_at: new.expires_at,
        }),
    ))
}

/// All mutations of a space and all handoff disclosures serialize on this row.
async fn owned(tx: &mut Tx<'_>, caller: &Caller, space: Uuid) -> Result<bool> {
    sqlx::query_scalar("SELECT closed FROM memory_space
        WHERE id = $1 AND consumer = $2 AND owner_client = $3 AND expires_at > clock_timestamp() FOR UPDATE")
        .bind(space).bind(&caller.consumer).bind(&caller.client).fetch_optional(&mut **tx).await?
        .ok_or_else(ApiError::not_found)
}

fn writable(closed: bool) -> Result<()> {
    if closed {
        Err(ApiError::conflict("memory_closed", "This space is closed."))
    } else {
        Ok(())
    }
}

async fn close(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path(space): Path<Uuid>,
) -> Result<StatusCode> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    let mut tx = engine.store.pool().begin().await?;
    owned(&mut tx, &caller, space).await?;
    sqlx::query("UPDATE memory_space SET closed = true WHERE id = $1")
        .bind(space)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct NewEntry {
    expected_revision: Option<i32>,
    text: String,
}

#[derive(Serialize)]
struct Entry {
    id: Uuid,
    revision: i32,
    text: String,
}

async fn write(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, entry)): Path<(Uuid, Uuid)>,
    Json(new): Json<NewEntry>,
) -> Result<Json<Entry>> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    if new.text.trim().is_empty() || new.text.len() > 8192 || new.text.contains('\0') {
        return Err(invalid());
    }
    let mut tx = engine.store.pool().begin().await?;
    writable(owned(&mut tx, &caller, space).await?)?;
    let existing: Option<(i32, bool, String)> = sqlx::query_as("SELECT e.revision, e.withdrawn, r.body
        FROM memory_entry e JOIN memory_revision r ON (r.space_id, r.entry_id, r.revision) = (e.space_id, e.id, e.revision)
        WHERE e.space_id = $1 AND e.id = $2")
        .bind(space).bind(entry).fetch_optional(&mut *tx).await?;
    let version = match existing {
        Some((_, true, _)) => return Err(stale()),
        Some((revision, false, body))
            if new.text == body
                && (new.expected_revision == Some(revision)
                    || new.expected_revision == revision.checked_sub(1).filter(|v| *v > 0)) =>
        {
            revision
        }
        Some((revision, false, _)) if new.expected_revision == Some(revision) && revision < 32 => {
            let next = revision + 1;
            sqlx::query("UPDATE memory_entry SET revision = $3 WHERE space_id = $1 AND id = $2")
                .bind(space)
                .bind(entry)
                .bind(next)
                .execute(&mut *tx)
                .await?;
            insert_revision(&mut tx, space, entry, next, &new.text).await?;
            next
        }
        None if new.expected_revision.is_none() => {
            let count: i64 =
                sqlx::query_scalar("SELECT count(*) FROM memory_entry WHERE space_id = $1")
                    .bind(space)
                    .fetch_one(&mut *tx)
                    .await?;
            if count >= 128 {
                return Err(full());
            }
            sqlx::query("INSERT INTO memory_entry (space_id, id, revision) VALUES ($1, $2, 1)")
                .bind(space)
                .bind(entry)
                .execute(&mut *tx)
                .await?;
            insert_revision(&mut tx, space, entry, 1, &new.text).await?;
            1
        }
        _ => return Err(stale()),
    };
    tx.commit().await?;
    Ok(Json(Entry {
        id: entry,
        revision: version,
        text: new.text,
    }))
}

async fn insert_revision(
    tx: &mut Tx<'_>,
    space: Uuid,
    entry: Uuid,
    revision: i32,
    text: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO memory_revision (space_id, entry_id, revision, body) VALUES ($1, $2, $3, $4)",
    )
    .bind(space)
    .bind(entry)
    .bind(revision)
    .bind(text)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn read_entry(
    engine: &Engine,
    caller: &Caller,
    space: Uuid,
    entry: Uuid,
    revision: Option<i32>,
) -> Result<Entry> {
    let mut tx = engine.store.pool().begin().await?;
    owned(&mut tx, caller, space).await?;
    let (version, text): (i32, String) = sqlx::query_as("SELECT r.revision, r.body FROM memory_entry e
        JOIN memory_revision r ON (r.space_id, r.entry_id) = (e.space_id, e.id)
        WHERE e.space_id = $1 AND e.id = $2 AND NOT e.withdrawn AND r.revision = COALESCE($3, e.revision)")
        .bind(space).bind(entry).bind(revision).fetch_optional(&mut *tx).await?.ok_or_else(ApiError::not_found)?;
    tx.commit().await?;
    Ok(Entry {
        id: entry,
        revision: version,
        text,
    })
}

async fn current(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, entry)): Path<(Uuid, Uuid)>,
) -> Result<Json<Entry>> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    Ok(Json(
        read_entry(&engine, &caller, space, entry, None).await?,
    ))
}

async fn revision(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, entry, revision)): Path<(Uuid, Uuid, i32)>,
) -> Result<Json<Entry>> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    Ok(Json(
        read_entry(&engine, &caller, space, entry, Some(revision)).await?,
    ))
}

async fn withdraw(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, entry)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    let mut tx = engine.store.pool().begin().await?;
    owned(&mut tx, &caller, space).await?;
    let changed =
        sqlx::query("UPDATE memory_entry SET withdrawn = true WHERE space_id = $1 AND id = $2")
            .bind(space)
            .bind(entry)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    if changed == 0 {
        return Err(ApiError::not_found());
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, PartialEq, Eq, sqlx::FromRow)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Part {
    entry_id: Uuid,
    revision: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewHandoff {
    recipient: String,
    entries: Vec<Part>,
}

async fn seal(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, handoff)): Path<(Uuid, Uuid)>,
    Json(new): Json<NewHandoff>,
) -> Result<StatusCode> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    if new.entries.is_empty()
        || new.entries.len() > 16
        || caller.client == new.recipient
        || !engine
            .auth
            .memory_recipient(&caller.consumer, &new.recipient)
        || new
            .entries
            .iter()
            .map(|p| p.entry_id)
            .collect::<HashSet<_>>()
            .len()
            != new.entries.len()
    {
        return Err(invalid());
    }
    let mut tx = engine.store.pool().begin().await?;
    writable(owned(&mut tx, &caller, space).await?)?;
    let existing: Option<(String, bool)> = sqlx::query_as(
        "SELECT recipient_client, revoked FROM memory_handoff WHERE space_id = $1 AND id = $2",
    )
    .bind(space)
    .bind(handoff)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((recipient, revoked)) = existing {
        let parts: Vec<Part> = sqlx::query_as("SELECT entry_id, revision FROM memory_handoff_part WHERE space_id = $1 AND handoff_id = $2 ORDER BY ordinal")
            .bind(space).bind(handoff).fetch_all(&mut *tx).await?;
        if revoked || recipient != new.recipient || parts != new.entries {
            return Err(stale());
        }
        entries_for(&mut tx, space, handoff).await?;
        tx.commit().await?;
        return Ok(StatusCode::NO_CONTENT);
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM memory_handoff WHERE space_id = $1")
        .bind(space)
        .fetch_one(&mut *tx)
        .await?;
    if count >= 64 {
        return Err(full());
    }
    sqlx::query("INSERT INTO memory_handoff (space_id, id, recipient_client) VALUES ($1, $2, $3)")
        .bind(space)
        .bind(handoff)
        .bind(new.recipient)
        .execute(&mut *tx)
        .await?;
    for (ordinal, part) in new.entries.into_iter().enumerate() {
        let current: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM memory_entry WHERE space_id = $1 AND id = $2 AND revision = $3 AND NOT withdrawn)")
            .bind(space).bind(part.entry_id).bind(part.revision).fetch_one(&mut *tx).await?;
        if !current {
            return Err(stale());
        }
        sqlx::query("INSERT INTO memory_handoff_part (space_id, handoff_id, entry_id, revision, ordinal) VALUES ($1, $2, $3, $4, $5)")
            .bind(space).bind(handoff).bind(part.entry_id).bind(part.revision).bind(ordinal as i32).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(StatusCode::CREATED)
}

async fn recipient(
    tx: &mut Tx<'_>,
    caller: &Caller,
    space: Uuid,
    handoff: Uuid,
) -> Result<Option<DateTime<Utc>>> {
    let active: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM memory_space s
        WHERE s.id = $1 AND s.consumer = $3 AND s.expires_at > clock_timestamp()
        AND EXISTS(SELECT 1 FROM memory_handoff h WHERE h.space_id = s.id AND h.id = $2
            AND h.recipient_client = $4 AND NOT h.revoked) FOR UPDATE OF s",
    )
    .bind(space)
    .bind(handoff)
    .bind(&caller.consumer)
    .bind(&caller.client)
    .fetch_optional(&mut **tx)
    .await?;
    if active.is_none() {
        return Err(ApiError::not_found());
    }
    // Recheck after the space lock, since revocation can commit while acquiring it.
    sqlx::query_scalar(
        "SELECT received_at FROM memory_handoff WHERE space_id = $1 AND id = $2
        AND recipient_client = $3 AND NOT revoked",
    )
    .bind(space)
    .bind(handoff)
    .bind(&caller.client)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(ApiError::not_found)
}

async fn entries_for(tx: &mut Tx<'_>, space: Uuid, handoff: Uuid) -> Result<Vec<Entry>> {
    let rows: Vec<(Uuid, i32, String, bool)> = sqlx::query_as("SELECT p.entry_id, p.revision, r.body, NOT e.withdrawn AND e.revision = p.revision
        FROM memory_handoff_part p JOIN memory_entry e ON (e.space_id, e.id) = (p.space_id, p.entry_id)
        JOIN memory_revision r ON (r.space_id, r.entry_id, r.revision) = (p.space_id, p.entry_id, p.revision)
        WHERE p.space_id = $1 AND p.handoff_id = $2 ORDER BY p.ordinal")
        .bind(space).bind(handoff).fetch_all(&mut **tx).await?;
    if rows.is_empty() || rows.iter().any(|row| !row.3) {
        return Err(stale());
    }
    Ok(rows
        .into_iter()
        .map(|(id, revision, text, _)| Entry { id, revision, text })
        .collect())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Handoff {
    id: Uuid,
    received_at: Option<DateTime<Utc>>,
    entries: Vec<Entry>,
}

async fn receive(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, handoff)): Path<(Uuid, Uuid)>,
) -> Result<Json<Handoff>> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    let mut tx = engine.store.pool().begin().await?;
    let received_at = recipient(&mut tx, &caller, space, handoff).await?;
    let entries = entries_for(&mut tx, space, handoff).await?;
    tx.commit().await?;
    Ok(Json(Handoff {
        id: handoff,
        received_at,
        entries,
    }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Receipt {
    id: Uuid,
    received_at: DateTime<Utc>,
}

async fn acknowledge(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, handoff)): Path<(Uuid, Uuid)>,
) -> Result<Json<Receipt>> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    let mut tx = engine.store.pool().begin().await?;
    recipient(&mut tx, &caller, space, handoff).await?;
    entries_for(&mut tx, space, handoff).await?;
    let received_at = sqlx::query_scalar(
        "UPDATE memory_handoff SET received_at = COALESCE(received_at, clock_timestamp())
        WHERE space_id = $1 AND id = $2 RETURNING received_at",
    )
    .bind(space)
    .bind(handoff)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(Receipt {
        id: handoff,
        received_at,
    }))
}

async fn revoke(
    State(engine): State<Arc<Engine>>,
    headers: HeaderMap,
    Path((space, handoff)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode> {
    let caller = engine.auth.authorize_memory(&headers).await?;
    let mut tx = engine.store.pool().begin().await?;
    owned(&mut tx, &caller, space).await?;
    let changed =
        sqlx::query("UPDATE memory_handoff SET revoked = true WHERE space_id = $1 AND id = $2")
            .bind(space)
            .bind(handoff)
            .execute(&mut *tx)
            .await?
            .rows_affected();
    if changed == 0 {
        return Err(ApiError::not_found());
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
