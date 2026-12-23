//! PostgreSQL storage: the source lifecycle, both search modes, index jobs and generations.

use std::{collections::HashSet, time::Duration};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgPool, Postgres, Transaction, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    config::EmbeddingsConfig,
    embeddings::{from_pgvector, to_pgvector},
    error::ApiError,
    journal::{Entry, Journal, SourceRetirement, Withdrawal},
    source::{self, MediaType},
    split::Passage,
};

/// The consumer and domain that every stored record belongs to.
#[derive(Debug, Clone, Copy)]
pub struct ScopeRef<'a> {
    pub consumer: &'a str,
    pub domain: &'a str,
}

#[derive(Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schema(rename_all = "camelCase")]
pub struct SourceRevision {
    pub source_key: String,
    pub revision: String,
}

// These parameter positions are shared by both search modes.
const RESTRICTED_REVISIONS: &str = "WITH allowed_revisions AS MATERIALIZED (
    SELECT r.id
    FROM unnest($5::text[], $6::text[]) AS allowed(source_key, revision)
    JOIN sources s ON s.scope_id = $1 AND s.source_key = allowed.source_key
    JOIN revisions r ON r.id = s.active_revision_id AND r.source_id = s.id
                    AND r.revision = allowed.revision AND r.state = 'ready'
)";

const RESTRICTED_JOIN: &str = "JOIN allowed_revisions a ON a.id = r.id";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expected {
    /// Publish only if the source has no active revision.
    CreateOnly,
    /// Replace exactly this active revision.
    Revision(String),
}

pub struct Publication<'a> {
    pub source_key: &'a str,
    pub revision: &'a str,
    pub media: MediaType,
    pub reference: Option<&'a str>,
    pub text: &'a str,
    pub expected: Expected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct FailureView {
    pub code: String,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OperationView {
    pub id: Uuid,
    pub source_key: String,
    pub revision: String,
    pub state: String,
    pub active_revision: Option<String>,
    pub failure: Option<FailureView>,
}

#[derive(Debug)]
pub enum PublishOutcome {
    /// New work was queued.
    Accepted(OperationView),
    /// The same publication was already received.
    Existing(OperationView),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub text: String,
    pub source_key: String,
    pub revision: String,
    pub reference: Option<String>,
    pub start_line: i32,
    pub end_line: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generation {
    pub id: i64,
    pub profile: String,
    pub dimensions: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    IndexRevision,
    BuildGeneration,
}

#[derive(Debug, Clone)]
pub struct Job {
    pub id: i64,
    pub kind: JobKind,
    pub scope_id: i64,
    pub revision_id: Option<i64>,
    pub generation_id: Option<i64>,
    pub token: Uuid,
    pub attempts: i32,
}

pub struct IndexInput {
    pub media: MediaType,
    pub content: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finalize {
    Published,
    /// The work no longer applies: the lease was lost or the source changed.
    Stale,
    /// The target generation changed; the job should run again.
    Retry,
}

/// The configured profile as it is recorded with each generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSpec {
    pub profile: String,
    pub dimensions: usize,
    pub fingerprint: String,
}

impl ProfileSpec {
    pub fn from_config(cfg: &EmbeddingsConfig) -> Self {
        let mut hasher = Sha256::new();
        for part in [
            cfg.model.as_str(),
            cfg.document_prefix.as_str(),
            cfg.query_prefix.as_str(),
            &cfg.dimensions.to_string(),
        ] {
            hasher.update((part.len() as u64).to_be_bytes());
            hasher.update(part.as_bytes());
        }
        Self {
            profile: cfg.profile.clone(),
            dimensions: cfg.dimensions,
            fingerprint: hasher
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        }
    }
}

type Tx<'a> = Transaction<'a, Postgres>;

#[derive(Clone)]
pub struct Store {
    pool: PgPool,
}

impl Store {
    pub async fn connect(url: &str, max_connections: u32) -> anyhow::Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .acquire_timeout(Duration::from_secs(5))
            .connect(url)
            .await?;
        Ok(Self { pool })
    }

    pub fn from_pool(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn migrate(&self) -> anyhow::Result<()> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        Ok(())
    }

    pub async fn ping(&self) -> bool {
        sqlx::query("SELECT 1").execute(&self.pool).await.is_ok()
    }

    pub(crate) async fn has_collections(&self) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM scopes)")
            .fetch_one(&self.pool)
            .await
    }

    pub(crate) async fn has_source_retirements(&self) -> Result<bool, sqlx::Error> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM sources WHERE retirement_confirmed IS NOT NULL)",
        )
        .fetch_one(&self.pool)
        .await
    }

    // ----- Profiles -----

    /// Records the profile on first use and refuses a profile ID whose settings changed.
    pub async fn register_profile(&self, spec: &ProfileSpec) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO embedding_profiles (profile, dimensions, fingerprint) VALUES ($1, $2, $3)
             ON CONFLICT (profile) DO NOTHING",
        )
        .bind(&spec.profile)
        .bind(spec.dimensions as i32)
        .bind(&spec.fingerprint)
        .execute(&self.pool)
        .await?;
        let (dimensions, fingerprint): (i32, String) = sqlx::query_as(
            "SELECT dimensions, fingerprint FROM embedding_profiles WHERE profile = $1",
        )
        .bind(&spec.profile)
        .fetch_one(&self.pool)
        .await?;
        anyhow::ensure!(
            dimensions as usize == spec.dimensions && fingerprint == spec.fingerprint,
            "YAKER_EMBEDDINGS_PROFILE {} was recorded with a different model, prefixes or dimensions; \
             choose a new profile ID so that the index is rebuilt",
            spec.profile
        );
        Ok(())
    }

    pub async fn profile_probes(
        &self,
        profile: &str,
    ) -> anyhow::Result<Option<(Vec<f32>, Vec<f32>)>> {
        let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT probe_document::text, probe_query::text FROM embedding_profiles WHERE profile = $1",
        )
        .bind(profile)
        .fetch_optional(&self.pool)
        .await?;
        Ok(match row {
            Some((Some(document), Some(query))) => {
                Some((from_pgvector(&document), from_pgvector(&query)))
            }
            _ => None,
        })
    }

    pub async fn record_probes(
        &self,
        profile: &str,
        document: &[f32],
        query: &[f32],
    ) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE embedding_profiles SET probe_document = $2::vector, probe_query = $3::vector
             WHERE profile = $1 AND probe_document IS NULL",
        )
        .bind(profile)
        .bind(to_pgvector(document))
        .bind(to_pgvector(query))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ----- Publication -----

    pub async fn publish(
        &self,
        scope: ScopeRef<'_>,
        publication: &Publication<'_>,
        max_pending: i64,
    ) -> Result<PublishOutcome, ApiError> {
        let digest = source::digest(publication.media, publication.reference, publication.text);
        let mut tx = self.pool.begin().await?;
        let scope_id = ensure_scope(&mut tx, scope).await?;

        let (source_id, generation, active_id, retirement) =
            lock_source(&mut tx, scope_id, publication.source_key).await?;
        if retirement.is_some() {
            return Err(ApiError::conflict(
                "source_retired",
                "This source key is permanently retired.",
            ));
        }
        if is_retired(&mut tx, source_id, publication.revision).await? {
            return Err(revision_reused(publication.revision));
        }
        let active = revision_name(&mut tx, active_id).await?;

        let existing: Option<(i64, String, String, Uuid, String, Option<bool>)> = sqlx::query_as(
            "SELECT r.id, r.digest, r.state, o.id, o.state, o.failure_retryable
             FROM revisions r JOIN operations o ON o.revision_id = r.id
             WHERE r.source_id = $1 AND r.revision = $2",
        )
        .bind(source_id)
        .bind(publication.revision)
        .fetch_optional(&mut *tx)
        .await?;

        if let Some((revision_id, old_digest, revision_state, operation_id, op_state, retryable)) =
            existing
        {
            if old_digest != digest || revision_state == "withdrawn" {
                return Err(revision_reused(publication.revision));
            }
            if !(op_state == "failed" && retryable == Some(true)) {
                tx.rollback().await?;
                let view = self.operation_by_id(operation_id).await?;
                return Ok(PublishOutcome::Existing(view));
            }

            check_no_pending(&mut tx, source_id).await?;
            check_expected(&publication.expected, active.as_deref())?;
            check_capacity(&mut tx, scope_id, max_pending).await?;
            sqlx::query(
                "UPDATE revisions SET state = 'pending', content = $2, reference = $3, source_generation = $4,
                     ready_at = NULL, hidden_at = NULL, erased_at = NULL
                 WHERE id = $1",
            )
            .bind(revision_id)
            .bind(publication.text)
            .bind(publication.reference)
            .bind(generation)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "UPDATE operations SET state = 'pending', failure_code = NULL, failure_retryable = NULL,
                     updated_at = now()
                 WHERE id = $1",
            )
            .bind(operation_id)
            .execute(&mut *tx)
            .await?;
            insert_index_job(&mut tx, scope_id, revision_id).await?;
            tx.commit().await?;
            let view = self.operation_by_id(operation_id).await?;
            return Ok(PublishOutcome::Accepted(view));
        }

        check_no_pending(&mut tx, source_id).await?;
        check_expected(&publication.expected, active.as_deref())?;
        check_capacity(&mut tx, scope_id, max_pending).await?;

        let revision_id: i64 = sqlx::query_scalar(
            "INSERT INTO revisions (source_id, revision, media_type, reference, content, digest, state, source_generation)
             VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7) RETURNING id",
        )
        .bind(source_id)
        .bind(publication.revision)
        .bind(publication.media.as_str())
        .bind(publication.reference)
        .bind(publication.text)
        .bind(&digest)
        .bind(generation)
        .fetch_one(&mut *tx)
        .await?;
        let operation_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO operations (id, scope_id, revision_id, state) VALUES ($1, $2, $3, 'pending')",
        )
        .bind(operation_id)
        .bind(scope_id)
        .bind(revision_id)
        .execute(&mut *tx)
        .await?;
        insert_index_job(&mut tx, scope_id, revision_id).await?;
        tx.commit().await?;

        let view = self.operation_by_id(operation_id).await?;
        Ok(PublishOutcome::Accepted(view))
    }

    /// The operation if it belongs to the scope; a foreign ID looks the same as an unknown one.
    pub async fn operation(
        &self,
        scope: ScopeRef<'_>,
        id: Uuid,
    ) -> Result<Option<OperationView>, ApiError> {
        let row = sqlx::query_as::<_, OperationRow>(&format!(
            "{OPERATION_SELECT} WHERE o.id = $1
               AND o.scope_id = (SELECT id FROM scopes WHERE consumer = $2 AND domain = $3)"
        ))
        .bind(id)
        .bind(scope.consumer)
        .bind(scope.domain)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(OperationRow::into_view))
    }

    async fn operation_by_id(&self, id: Uuid) -> Result<OperationView, ApiError> {
        let row = sqlx::query_as::<_, OperationRow>(&format!("{OPERATION_SELECT} WHERE o.id = $1"))
            .bind(id)
            .fetch_one(&self.pool)
            .await?;
        Ok(row.into_view())
    }

    // ----- Withdrawal -----

    /// Hides the source in both modes and stops pending work. The journal entry is on disk
    /// before the change commits.
    pub async fn withdraw(
        &self,
        scope: ScopeRef<'_>,
        source_key: &str,
        expected: &str,
        journal: &Journal,
    ) -> Result<(), ApiError> {
        let mut tx = self.pool.begin().await?;
        let scope_id = ensure_scope(&mut tx, scope).await?;
        let (source_id, generation, active_id, _) =
            lock_source(&mut tx, scope_id, source_key).await?;
        if is_retired(&mut tx, source_id, expected).await? {
            return Ok(());
        }

        let expected_state: Option<String> = sqlx::query_scalar(
            "SELECT state FROM revisions WHERE source_id = $1 AND revision = $2",
        )
        .bind(source_id)
        .bind(expected)
        .fetch_optional(&mut *tx)
        .await?;
        if expected_state.as_deref() == Some("withdrawn") {
            return Ok(());
        }

        let live: Vec<(i64, String, String)> = sqlx::query_as(
            "SELECT id, revision, state FROM revisions
             WHERE source_id = $1 AND state IN ('ready', 'pending') ORDER BY id",
        )
        .bind(source_id)
        .fetch_all(&mut *tx)
        .await?;
        let target = live
            .iter()
            .find(|(id, _, _)| Some(*id) == active_id)
            .or_else(|| live.iter().find(|(_, _, state)| state == "pending"));
        let (generation, revisions) = if let Some((_, target_name, _)) = target {
            if target_name != expected {
                return Err(ApiError::conflict(
                    "revision_mismatch",
                    format!(
                        "The current revision of this source is {target_name}, not {expected}."
                    ),
                ));
            }

            let next_generation = generation + 1;
            let ids: Vec<i64> = live.iter().map(|(id, _, _)| *id).collect();
            apply_withdrawal(&mut tx, source_id, Some(next_generation), &ids).await?;
            (
                Some(next_generation),
                live.into_iter().map(|(_, revision, _)| revision).collect(),
            )
        } else {
            (None, vec![expected.to_string()])
        };

        // Hold the same source lock as publication until the journal and DB both record the retirement.
        record_retirements(&mut tx, source_id, &revisions).await?;
        journal
            .append(&Withdrawal {
                consumer: scope.consumer.to_string(),
                domain: scope.domain.to_string(),
                source_key: source_key.to_string(),
                generation,
                revisions,
                withdrawn_at: Utc::now(),
            })
            .await
            .map_err(ApiError::internal)?;
        tx.commit().await?;
        Ok(())
    }

    /// Commits the database fence before appending, so an interrupted request
    /// leaves the source unavailable even if the process keeps serving.
    pub async fn retire_source(
        &self,
        scope: ScopeRef<'_>,
        source_key: &str,
        journal: &Journal,
    ) -> Result<(), ApiError> {
        let mut tx = self.pool.begin().await?;
        let scope_id = ensure_scope(&mut tx, scope).await?;
        let (source_id, generation, _, retirement) =
            lock_source(&mut tx, scope_id, source_key).await?;
        if retirement == Some(true) {
            return Ok(());
        }
        if retirement.is_none() {
            sqlx::query("SET LOCAL synchronous_commit = on")
                .execute(&mut *tx)
                .await?;
            fence_source(&mut tx, source_id, generation).await?;
        }
        tx.commit().await?;

        // Repeat callers serialize here. Only a synced journal record can
        // change the durable fence from pending to confirmed.
        let mut tx = self.pool.begin().await?;
        let (source_id, _, _, retirement) = lock_source(&mut tx, scope_id, source_key).await?;
        if retirement == Some(true) {
            return Ok(());
        }
        sqlx::query("SET LOCAL synchronous_commit = on")
            .execute(&mut *tx)
            .await?;
        journal
            .append_source_retirement(&SourceRetirement {
                consumer: scope.consumer.to_string(),
                domain: scope.domain.to_string(),
                source_key: source_key.to_string(),
                retired_at: Utc::now(),
            })
            .await
            .map_err(ApiError::internal)?;
        confirm_source_retirement(&mut tx, source_id).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Re-applies retirements even if the backup predates the collection or source.
    pub async fn replay_withdrawals(&self, entries: &[Entry]) -> anyhow::Result<usize> {
        let permanent: HashSet<_> = entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::SourceRetirement(entry) => Some((
                    entry.consumer.as_str(),
                    entry.domain.as_str(),
                    entry.source_key.as_str(),
                )),
                Entry::Withdrawal(_) => None,
            })
            .collect();
        let confirmed: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT sc.consumer, sc.domain, s.source_key FROM sources s
             JOIN scopes sc ON sc.id = s.scope_id WHERE s.retirement_confirmed",
        )
        .fetch_all(&self.pool)
        .await?;
        anyhow::ensure!(
            confirmed.iter().all(|(consumer, domain, key)| {
                permanent.contains(&(consumer.as_str(), domain.as_str(), key.as_str()))
            }),
            "the withdrawal journal is missing a confirmed source retirement"
        );

        let mut reapplied = 0;
        for entry in entries {
            let (consumer, domain, key) = match entry {
                Entry::Withdrawal(entry) => (&entry.consumer, &entry.domain, &entry.source_key),
                Entry::SourceRetirement(entry) => {
                    (&entry.consumer, &entry.domain, &entry.source_key)
                }
            };
            let scope = ScopeRef { consumer, domain };
            let mut tx = self.pool.begin().await?;
            let scope_id = ensure_scope(&mut tx, scope).await?;
            let (source_id, generation, _, retirement) =
                lock_source(&mut tx, scope_id, key).await?;
            let changed = match entry {
                Entry::Withdrawal(entry) => {
                    let added = record_retirements(&mut tx, source_id, &entry.revisions).await?;
                    let ids: Vec<i64> = sqlx::query_scalar(
                        "SELECT id FROM revisions
                         WHERE source_id = $1 AND state IN ('ready', 'pending')
                           AND (revision = ANY($2) OR source_generation < $3)",
                    )
                    .bind(source_id)
                    .bind(&entry.revisions)
                    .bind(entry.generation)
                    .fetch_all(&mut *tx)
                    .await?;

                    let advances_generation =
                        entry.generation.is_some_and(|fence| fence > generation);
                    if !ids.is_empty() || advances_generation {
                        apply_withdrawal(&mut tx, source_id, entry.generation, &ids).await?;
                    }
                    added > 0 || !ids.is_empty() || advances_generation
                }
                Entry::SourceRetirement(_) => {
                    if retirement.is_none() {
                        fence_source(&mut tx, source_id, generation).await?;
                    }
                    if retirement != Some(true) {
                        confirm_source_retirement(&mut tx, source_id).await?;
                    }
                    retirement != Some(true)
                }
            };
            tx.commit().await?;
            if changed {
                reapplied += 1;
                tracing::warn!(
                    consumer = %consumer,
                    domain = %domain,
                    "re-applied a retirement that the database had lost"
                );
            }
        }
        Ok(reapplied)
    }

    // ----- Search -----

    pub async fn find_scope(&self, scope: ScopeRef<'_>) -> Result<Option<i64>, sqlx::Error> {
        sqlx::query_scalar("SELECT id FROM scopes WHERE consumer = $1 AND domain = $2")
            .bind(scope.consumer)
            .bind(scope.domain)
            .fetch_optional(&self.pool)
            .await
    }

    /// Ranks current passages by literal identifier matches, then by word matches.
    /// Words are alternatives unless the query excludes one.
    pub async fn search_text(
        &self,
        scope_id: i64,
        query: &str,
        limit: usize,
        allowed: Option<&[SourceRevision]>,
    ) -> Result<Vec<SearchHit>, ApiError> {
        let parsed: String = sqlx::query_scalar("SELECT websearch_to_tsquery('simple', $1)::text")
            .bind(query)
            .fetch_one(&self.pool)
            .await?;
        if parsed.trim().is_empty() {
            return Ok(Vec::new());
        }
        let identifiers = if parsed.contains('!') {
            Vec::new()
        } else {
            query_identifiers(query)
        };
        let tsquery = if parsed.contains('!') {
            parsed
        } else {
            parsed.replace(" & ", " | ")
        };
        let (cte, join) = allowed.map_or(("", ""), |_| (RESTRICTED_REVISIONS, RESTRICTED_JOIN));
        let sql = format!(
            "{cte}
             SELECT p.body AS text, s.source_key, r.revision, r.reference, p.start_line, p.end_line
             FROM passages p
             JOIN revisions r ON r.id = p.revision_id
             JOIN sources s ON s.active_revision_id = r.id
             {join}
             WHERE s.scope_id = $1 AND p.lexemes @@ $2::tsquery
             ORDER BY (SELECT count(*) FROM unnest($4::text[]) AS identifier(term)
                       WHERE term = ANY(regexp_split_to_array(lower(p.body), '[^[:alnum:]_-]+')))
                      DESC, ts_rank_cd(p.lexemes, $2::tsquery) DESC, s.source_key, p.ordinal
             LIMIT $3"
        );
        let mut query = sqlx::query_as::<_, SearchHit>(&sql)
            .bind(scope_id)
            .bind(&tsquery)
            .bind(limit as i64)
            .bind(&identifiers);
        if let Some(allowed) = allowed {
            let (keys, revisions): (Vec<_>, Vec<_>) = allowed
                .iter()
                .map(|pair| (pair.source_key.as_str(), pair.revision.as_str()))
                .unzip();
            query = query.bind(keys).bind(revisions);
        }
        let hits = query.fetch_all(&self.pool).await?;
        Ok(hits)
    }

    pub async fn active_generation(
        &self,
        scope_id: i64,
    ) -> Result<Option<Generation>, sqlx::Error> {
        let row: Option<(i64, String, i32)> = sqlx::query_as(
            "SELECT id, profile, dimensions FROM index_generations WHERE scope_id = $1 AND state = 'active'",
        )
        .bind(scope_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|(id, profile, dimensions)| Generation {
            id,
            profile,
            dimensions: dimensions as usize,
        }))
    }

    /// Ranks current passages by vector distance, provided the generation is still active.
    pub async fn search_semantic(
        &self,
        scope_id: i64,
        generation: &Generation,
        vector: &[f32],
        limit: usize,
        allowed: Option<&[SourceRevision]>,
    ) -> Result<Vec<SearchHit>, ApiError> {
        if vector.len() != generation.dimensions {
            return Err(ApiError::unavailable(
                "embedding_incompatible",
                "The query embedding does not match the index. Semantic search is paused.",
            ));
        }
        let mut tx = self.pool.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        let current: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM index_generations WHERE scope_id = $1 AND state = 'active'",
        )
        .bind(scope_id)
        .fetch_optional(&mut *tx)
        .await?;
        if current != Some(generation.id) {
            return Err(ApiError::unavailable(
                "index_changed",
                "The semantic index changed during the search. Retry the request.",
            ));
        }
        let (cte, join) = allowed.map_or(("", ""), |_| (RESTRICTED_REVISIONS, RESTRICTED_JOIN));
        let sql = format!(
            "{cte}
             SELECT p.body AS text, s.source_key, r.revision, r.reference, p.start_line, p.end_line
             FROM passage_vectors v
             JOIN passages p ON p.id = v.passage_id
             JOIN revisions r ON r.id = p.revision_id
             JOIN sources s ON s.active_revision_id = r.id
             {join}
             WHERE s.scope_id = $1 AND v.generation_id = $2
             ORDER BY v.embedding <=> $3::vector, s.source_key, p.ordinal
             LIMIT $4"
        );
        let mut query = sqlx::query_as::<_, SearchHit>(&sql)
            .bind(scope_id)
            .bind(generation.id)
            .bind(to_pgvector(vector))
            .bind(limit as i64);
        if let Some(allowed) = allowed {
            let (keys, revisions): (Vec<_>, Vec<_>) = allowed
                .iter()
                .map(|pair| (pair.source_key.as_str(), pair.revision.as_str()))
                .unzip();
            query = query.bind(keys).bind(revisions);
        }
        let hits = query.fetch_all(&mut *tx).await?;
        tx.commit().await?;
        Ok(hits)
    }

    // ----- Jobs -----

    pub async fn lease_job(&self, lease: Duration) -> anyhow::Result<Option<Job>> {
        let token = Uuid::new_v4();
        let row: Option<JobRow> = sqlx::query_as(
            "UPDATE jobs SET lease_token = $1, lease_until = now() + make_interval(secs => $2), attempts = attempts + 1
             WHERE id = (
                 SELECT id FROM jobs
                 WHERE available_at <= now() AND (lease_until IS NULL OR lease_until < now())
                 ORDER BY available_at, id
                 FOR UPDATE SKIP LOCKED
                 LIMIT 1
             )
             RETURNING id, kind, scope_id, revision_id, generation_id, attempts",
        )
        .bind(token)
        .bind(lease.as_secs_f64())
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|row| Job {
            id: row.id,
            kind: if row.kind == "build_generation" {
                JobKind::BuildGeneration
            } else {
                JobKind::IndexRevision
            },
            scope_id: row.scope_id,
            revision_id: row.revision_id,
            generation_id: row.generation_id,
            token,
            attempts: row.attempts,
        }))
    }

    /// Gives the job back so that it runs again after `delay`.
    pub async fn release_job(&self, job: &Job, delay: Duration) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE jobs SET lease_token = NULL, lease_until = NULL,
                 available_at = now() + make_interval(secs => $3)
             WHERE id = $1 AND lease_token = $2",
        )
        .bind(job.id)
        .bind(job.token)
        .bind(delay.as_secs_f64())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Extends the lease; false means another worker or a withdrawal took the job.
    pub async fn extend_lease(&self, job: &Job, lease: Duration) -> anyhow::Result<bool> {
        let updated = sqlx::query(
            "UPDATE jobs SET lease_until = now() + make_interval(secs => $3)
             WHERE id = $1 AND lease_token = $2",
        )
        .bind(job.id)
        .bind(job.token)
        .bind(lease.as_secs_f64())
        .execute(&self.pool)
        .await?
        .rows_affected();
        Ok(updated == 1)
    }

    /// The pending revision to index, or `None` after dropping a job that no longer applies.
    pub async fn index_input(&self, job: &Job) -> anyhow::Result<Option<IndexInput>> {
        let row: Option<(String, Option<String>, String, i64, i64)> = sqlx::query_as(
            "SELECT r.media_type, r.content, r.state, r.source_generation, s.generation
             FROM revisions r JOIN sources s ON s.id = r.source_id WHERE r.id = $1",
        )
        .bind(job.revision_id)
        .fetch_optional(&self.pool)
        .await?;
        match row {
            Some((media, Some(content), state, published_at, current))
                if state == "pending" && published_at == current =>
            {
                Ok(Some(IndexInput {
                    media: MediaType::from_stored(&media),
                    content,
                }))
            }
            _ => {
                self.drop_job(job).await?;
                Ok(None)
            }
        }
    }

    async fn drop_job(&self, job: &Job) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM jobs WHERE id = $1 AND lease_token = $2")
            .bind(job.id)
            .bind(job.token)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// The generation that new vectors for the scope go into, creating or replacing generations
    /// so that the configured profile always has one.
    pub async fn ensure_generation(
        &self,
        scope_id: i64,
        spec: &ProfileSpec,
    ) -> anyhow::Result<Generation> {
        let mut tx = self.pool.begin().await?;
        lock_scope(&mut tx, scope_id).await?;
        let rows: Vec<(i64, String, i32, String)> = sqlx::query_as(
            "SELECT id, profile, dimensions, state FROM index_generations
             WHERE scope_id = $1 AND state IN ('active', 'building')",
        )
        .bind(scope_id)
        .fetch_all(&mut *tx)
        .await?;
        let active = rows.iter().find(|r| r.3 == "active");
        let building = rows.iter().find(|r| r.3 == "building");
        let matches =
            |r: &(i64, String, i32, String)| r.1 == spec.profile && r.2 as usize == spec.dimensions;

        let target = match (active, building) {
            (None, _) => {
                if let Some(b) = building {
                    delete_generation(&mut tx, b.0).await?;
                }
                insert_generation(&mut tx, scope_id, spec, "active").await?
            }
            (Some(a), building) if matches(a) => {
                if let Some(b) = building {
                    delete_generation(&mut tx, b.0).await?;
                }
                a.0
            }
            (Some(_), Some(b)) if matches(b) => b.0,
            (Some(_), building) => {
                if let Some(b) = building {
                    delete_generation(&mut tx, b.0).await?;
                }
                let id = insert_generation(&mut tx, scope_id, spec, "building").await?;
                tracing::info!(scope_id, profile = %spec.profile, "rebuilding a semantic index for a new profile");
                id
            }
        };
        if active.is_some_and(|a| a.0 != target) {
            sqlx::query(
                "INSERT INTO jobs (kind, scope_id, generation_id) VALUES ('build_generation', $1, $2)
                 ON CONFLICT (generation_id) DO NOTHING",
            )
            .bind(scope_id)
            .bind(target)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(Generation {
            id: target,
            profile: spec.profile.clone(),
            dimensions: spec.dimensions,
        })
    }

    /// Scopes that already hold an index, so that startup can bring each to the configured profile.
    pub async fn indexed_scopes(&self) -> anyhow::Result<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT DISTINCT scope_id FROM index_generations WHERE state IN ('active', 'building')",
        )
        .fetch_all(&self.pool)
        .await?)
    }

    /// Replaces the revision's passages and returns their IDs in order.
    pub async fn store_passages(
        &self,
        revision_id: i64,
        content: &str,
        passages: &[Passage],
    ) -> anyhow::Result<Vec<i64>> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM passages WHERE revision_id = $1")
            .bind(revision_id)
            .execute(&mut *tx)
            .await?;
        let ordinals: Vec<i32> = passages.iter().map(|p| p.ordinal as i32).collect();
        let bodies: Vec<&str> = passages.iter().map(|p| p.text(content)).collect();
        let start_lines: Vec<i32> = passages.iter().map(|p| p.start_line as i32).collect();
        let end_lines: Vec<i32> = passages.iter().map(|p| p.end_line as i32).collect();
        let start_bytes: Vec<i32> = passages.iter().map(|p| p.start_byte as i32).collect();
        let end_bytes: Vec<i32> = passages.iter().map(|p| p.end_byte as i32).collect();
        let mut rows: Vec<(i64, i32)> = sqlx::query_as(
            "INSERT INTO passages (revision_id, ordinal, body, start_line, end_line, start_byte, end_byte)
             SELECT $1, * FROM unnest($2::int[], $3::text[], $4::int[], $5::int[], $6::int[], $7::int[])
             RETURNING id, ordinal",
        )
        .bind(revision_id)
        .bind(&ordinals)
        .bind(&bodies)
        .bind(&start_lines)
        .bind(&end_lines)
        .bind(&start_bytes)
        .bind(&end_bytes)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        rows.sort_by_key(|r| r.1);
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    /// Publishes the revision for both modes if the lease, source generation, target profile
    /// and passage count still hold.
    pub async fn finalize_index(
        &self,
        job: &Job,
        target: &Generation,
        passage_ids: &[i64],
        vectors: &[Vec<f32>],
    ) -> anyhow::Result<Finalize> {
        let revision_id = job.revision_id.unwrap_or_default();
        let mut tx = self.pool.begin().await?;
        lock_scope(&mut tx, job.scope_id).await?;
        let (source_id, generation, active_id, retirement): (i64, i64, Option<i64>, Option<bool>) =
            sqlx::query_as(
                "SELECT s.id, s.generation, s.active_revision_id, s.retirement_confirmed
             FROM sources s JOIN revisions r ON r.source_id = s.id
             WHERE r.id = $1 FOR UPDATE OF s",
            )
            .bind(revision_id)
            .fetch_one(&mut *tx)
            .await?;

        if !holds_lease(&mut tx, job).await? {
            return Ok(Finalize::Stale);
        }
        let (state, published_at): (String, i64) =
            sqlx::query_as("SELECT state, source_generation FROM revisions WHERE id = $1")
                .bind(revision_id)
                .fetch_one(&mut *tx)
                .await?;
        if retirement.is_some() || state != "pending" || published_at != generation {
            sqlx::query("DELETE FROM jobs WHERE id = $1")
                .bind(job.id)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
            return Ok(Finalize::Stale);
        }

        let current: Option<(String, i32, String)> = sqlx::query_as(
            "SELECT profile, dimensions, state FROM index_generations WHERE id = $1",
        )
        .bind(target.id)
        .fetch_optional(&mut *tx)
        .await?;
        let target_ok = current.is_some_and(|(profile, dimensions, state)| {
            profile == target.profile
                && dimensions as usize == target.dimensions
                && (state == "active" || state == "building")
        });
        if !target_ok {
            return Ok(Finalize::Retry);
        }

        let stored: i64 =
            sqlx::query_scalar("SELECT count(*) FROM passages WHERE revision_id = $1")
                .bind(revision_id)
                .fetch_one(&mut *tx)
                .await?;
        anyhow::ensure!(
            stored as usize == passage_ids.len() && passage_ids.len() == vectors.len(),
            "passage count changed while indexing"
        );
        anyhow::ensure!(
            vectors.iter().all(|v| v.len() == target.dimensions),
            "a vector does not match the generation's dimensions"
        );

        insert_vectors(&mut tx, target.id, passage_ids, vectors).await?;
        if let Some(previous) = active_id.filter(|&id| id != revision_id) {
            sqlx::query(
                "UPDATE revisions SET state = 'superseded', hidden_at = now() WHERE id = $1",
            )
            .bind(previous)
            .execute(&mut *tx)
            .await?;
        }
        sqlx::query("UPDATE sources SET active_revision_id = $2 WHERE id = $1")
            .bind(source_id)
            .bind(revision_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE revisions SET state = 'ready', ready_at = now() WHERE id = $1")
            .bind(revision_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "UPDATE operations SET state = 'ready', updated_at = now() WHERE revision_id = $1",
        )
        .bind(revision_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM jobs WHERE id = $1")
            .bind(job.id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(Finalize::Published)
    }

    /// Marks the publication failed. A replaced revision stays the searchable one.
    pub async fn fail_index(&self, job: &Job, code: &str, retryable: bool) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;
        let revision_id: Option<Option<i64>> = sqlx::query_scalar(
            "DELETE FROM jobs WHERE id = $1 AND lease_token = $2 RETURNING revision_id",
        )
        .bind(job.id)
        .bind(job.token)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(Some(revision_id)) = revision_id else {
            return Ok(());
        };
        sqlx::query(
            "UPDATE revisions SET state = 'failed', hidden_at = now() WHERE id = $1 AND state = 'pending'",
        )
        .bind(revision_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE operations SET state = 'failed', failure_code = $2, failure_retryable = $3, updated_at = now()
             WHERE revision_id = $1 AND state = 'pending'",
        )
        .bind(revision_id)
        .bind(code)
        .bind(retryable)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM passages WHERE revision_id = $1")
            .bind(revision_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The building generation's scope, or `None` after dropping a build that no longer applies.
    pub async fn build_target(
        &self,
        job: &Job,
        spec: &ProfileSpec,
    ) -> anyhow::Result<Option<Generation>> {
        let row: Option<(String, i32, String)> = sqlx::query_as(
            "SELECT profile, dimensions, state FROM index_generations WHERE id = $1",
        )
        .bind(job.generation_id)
        .fetch_optional(&self.pool)
        .await?;
        match row {
            Some((profile, dimensions, state))
                if state == "building"
                    && profile == spec.profile
                    && dimensions as usize == spec.dimensions =>
            {
                Ok(Some(Generation {
                    id: job.generation_id.unwrap_or_default(),
                    profile,
                    dimensions: dimensions as usize,
                }))
            }
            _ => {
                self.drop_job(job).await?;
                Ok(None)
            }
        }
    }

    /// Current passages in the scope that still lack a vector in the generation.
    pub async fn missing_passages(
        &self,
        scope_id: i64,
        generation_id: i64,
        limit: usize,
    ) -> anyhow::Result<Vec<(i64, String)>> {
        Ok(sqlx::query_as(
            "SELECT p.id, p.body FROM passages p
             JOIN sources s ON s.active_revision_id = p.revision_id
             WHERE s.scope_id = $1
               AND NOT EXISTS (SELECT 1 FROM passage_vectors v WHERE v.generation_id = $2 AND v.passage_id = p.id)
             ORDER BY p.id
             LIMIT $3",
        )
        .bind(scope_id)
        .bind(generation_id)
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?)
    }

    pub async fn store_build_vectors(
        &self,
        target: &Generation,
        passage_ids: &[i64],
        vectors: &[Vec<f32>],
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            vectors.iter().all(|v| v.len() == target.dimensions),
            "a vector does not match the generation's dimensions"
        );
        let mut tx = self.pool.begin().await?;
        let building: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM index_generations WHERE id = $1 AND state = 'building' FOR SHARE)",
        )
        .bind(target.id)
        .fetch_one(&mut *tx)
        .await?;
        if building {
            insert_vectors(&mut tx, target.id, passage_ids, vectors).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Makes the building generation active once every current passage has a vector in it.
    pub async fn swap_generation(&self, job: &Job, target: &Generation) -> anyhow::Result<bool> {
        let mut tx = self.pool.begin().await?;
        lock_scope(&mut tx, job.scope_id).await?;
        if !holds_lease(&mut tx, job).await? {
            return Ok(false);
        }
        let incomplete: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM passages p JOIN sources s ON s.active_revision_id = p.revision_id
                 WHERE s.scope_id = $1
                   AND NOT EXISTS (SELECT 1 FROM passage_vectors v WHERE v.generation_id = $2 AND v.passage_id = p.id)
             )",
        )
        .bind(job.scope_id)
        .bind(target.id)
        .fetch_one(&mut *tx)
        .await?;
        if incomplete {
            return Ok(false);
        }
        let retired: Option<i64> = sqlx::query_scalar(
            "UPDATE index_generations SET state = 'retired', retired_at = now()
             WHERE scope_id = $1 AND state = 'active' RETURNING id",
        )
        .bind(job.scope_id)
        .fetch_optional(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE index_generations SET state = 'active', activated_at = now() WHERE id = $1 AND state = 'building'",
        )
        .bind(target.id)
        .execute(&mut *tx)
        .await?;
        if let Some(old) = retired {
            sqlx::query("DELETE FROM passage_vectors WHERE generation_id = $1")
                .bind(old)
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("DELETE FROM jobs WHERE id = $1")
            .bind(job.id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        tracing::info!(scope_id = job.scope_id, profile = %target.profile, "semantic index rebuilt");
        Ok(true)
    }

    /// Erases text and passages of revisions that no search can reach and that have been
    /// hidden for longer than the erasure period.
    pub async fn purge(&self, period: Duration) -> anyhow::Result<i64> {
        let erased: i64 = sqlx::query_scalar(
            "WITH erased AS (
                 UPDATE revisions SET content = NULL, reference = NULL, erased_at = now()
                 WHERE erased_at IS NULL
                   AND state IN ('withdrawn', 'superseded', 'failed')
                   AND hidden_at < now() - make_interval(secs => $1)
                 RETURNING id
             ), removed AS (
                 DELETE FROM passages WHERE revision_id IN (SELECT id FROM erased) RETURNING 1
             )
             SELECT count(*) FROM erased",
        )
        .bind(period.as_secs_f64())
        .fetch_one(&self.pool)
        .await?;
        Ok(erased)
    }
}

const OPERATION_SELECT: &str = "SELECT o.id, s.source_key, r.revision, o.state, o.failure_code,
        o.failure_retryable, a.revision AS active_revision
    FROM operations o
    JOIN revisions r ON r.id = o.revision_id
    JOIN sources s ON s.id = r.source_id
    LEFT JOIN revisions a ON a.id = s.active_revision_id";

#[derive(sqlx::FromRow)]
struct JobRow {
    id: i64,
    kind: String,
    scope_id: i64,
    revision_id: Option<i64>,
    generation_id: Option<i64>,
    attempts: i32,
}

#[derive(sqlx::FromRow)]
struct OperationRow {
    id: Uuid,
    source_key: String,
    revision: String,
    state: String,
    failure_code: Option<String>,
    failure_retryable: Option<bool>,
    active_revision: Option<String>,
}

impl OperationRow {
    fn into_view(self) -> OperationView {
        OperationView {
            id: self.id,
            source_key: self.source_key,
            revision: self.revision,
            state: self.state,
            active_revision: self.active_revision,
            failure: self.failure_code.map(|code| FailureView {
                code,
                retryable: self.failure_retryable.unwrap_or(false),
            }),
        }
    }
}

fn query_identifiers(query: &str) -> Vec<String> {
    let mut identifiers = Vec::new();
    for token in query.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_') {
        let token = token.trim_matches(['-', '_']);
        let has_letter = token.chars().any(|c| c.is_alphabetic());
        let has_number = token.chars().any(|c| c.is_ascii_digit());
        if has_letter && (has_number || token.contains('-') || token.contains('_')) {
            let term = token.to_lowercase();
            if !identifiers.contains(&term) {
                identifiers.push(term);
            }
        }
    }
    identifiers
}

async fn ensure_scope(tx: &mut Tx<'_>, scope: ScopeRef<'_>) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO scopes (consumer, domain) VALUES ($1, $2) ON CONFLICT (consumer, domain) DO NOTHING",
    )
    .bind(scope.consumer)
    .bind(scope.domain)
    .execute(&mut **tx)
    .await?;
    sqlx::query_scalar("SELECT id FROM scopes WHERE consumer = $1 AND domain = $2")
        .bind(scope.consumer)
        .bind(scope.domain)
        .fetch_one(&mut **tx)
        .await
}

/// Serializes a publication or withdrawal even if this is the first operation on the key.
async fn lock_source(
    tx: &mut Tx<'_>,
    scope_id: i64,
    source_key: &str,
) -> Result<(i64, i64, Option<i64>, Option<bool>), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sources (scope_id, source_key) VALUES ($1, $2)
         ON CONFLICT (scope_id, source_key) DO NOTHING",
    )
    .bind(scope_id)
    .bind(source_key)
    .execute(&mut **tx)
    .await?;
    sqlx::query_as(
        "SELECT id, generation, active_revision_id, retirement_confirmed FROM sources
         WHERE scope_id = $1 AND source_key = $2 FOR UPDATE",
    )
    .bind(scope_id)
    .bind(source_key)
    .fetch_one(&mut **tx)
    .await
}

async fn is_retired(tx: &mut Tx<'_>, source_id: i64, revision: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM retired_source_revisions WHERE source_id = $1 AND revision = $2)",
    )
    .bind(source_id)
    .bind(revision)
    .fetch_one(&mut **tx)
    .await
}

async fn record_retirements(
    tx: &mut Tx<'_>,
    source_id: i64,
    revisions: &[String],
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO retired_source_revisions (source_id, revision)
         SELECT $1, unnest($2::text[]) ON CONFLICT DO NOTHING",
    )
    .bind(source_id)
    .bind(revisions)
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected())
}

fn revision_reused(revision: &str) -> ApiError {
    ApiError::conflict(
        "revision_reused",
        format!(
            "Revision {revision} of this source was already used for other content or withdrawn. Publish a new revision.",
        ),
    )
}

async fn lock_scope(tx: &mut Tx<'_>, scope_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT id FROM scopes WHERE id = $1 FOR UPDATE")
        .bind(scope_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn holds_lease(tx: &mut Tx<'_>, job: &Job) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM jobs WHERE id = $1 AND lease_token = $2)")
        .bind(job.id)
        .bind(job.token)
        .fetch_one(&mut **tx)
        .await
}

async fn revision_name(tx: &mut Tx<'_>, id: Option<i64>) -> Result<Option<String>, sqlx::Error> {
    match id {
        None => Ok(None),
        Some(id) => {
            sqlx::query_scalar("SELECT revision FROM revisions WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await
        }
    }
}

async fn check_no_pending(tx: &mut Tx<'_>, source_id: i64) -> Result<(), ApiError> {
    let pending: Option<String> = sqlx::query_scalar(
        "SELECT revision FROM revisions WHERE source_id = $1 AND state = 'pending' LIMIT 1",
    )
    .bind(source_id)
    .fetch_optional(&mut **tx)
    .await?;
    match pending {
        None => Ok(()),
        Some(revision) => Err(ApiError::conflict(
            "publication_pending",
            format!(
                "Revision {revision} of this source is still being indexed. Retry when it finishes."
            ),
        )
        .retryable(true)),
    }
}

fn check_expected(expected: &Expected, active: Option<&str>) -> Result<(), ApiError> {
    match (expected, active) {
        (Expected::CreateOnly, None) => Ok(()),
        (Expected::Revision(want), Some(have)) if want == have => Ok(()),
        (_, Some(have)) => Err(ApiError::conflict(
            "revision_mismatch",
            format!("The current revision of this source is {have}."),
        )),
        (Expected::Revision(_), None) => Err(ApiError::conflict(
            "revision_mismatch",
            "This source has no current revision. Send expectedRevision as null to create it.",
        )),
    }
}

async fn check_capacity(tx: &mut Tx<'_>, scope_id: i64, max_pending: i64) -> Result<(), ApiError> {
    let pending: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revisions r JOIN sources s ON s.id = r.source_id
         WHERE s.scope_id = $1 AND r.state = 'pending'",
    )
    .bind(scope_id)
    .fetch_one(&mut **tx)
    .await?;
    if pending >= max_pending {
        return Err(ApiError::new(
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "too_many_pending",
            "This domain has too many publications waiting to be indexed. Retry later.",
        ));
    }
    Ok(())
}

async fn insert_index_job(
    tx: &mut Tx<'_>,
    scope_id: i64,
    revision_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO jobs (kind, scope_id, revision_id) VALUES ('index_revision', $1, $2)")
        .bind(scope_id)
        .bind(revision_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn fence_source(tx: &mut Tx<'_>, source_id: i64, generation: i64) -> Result<(), sqlx::Error> {
    let ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM revisions WHERE source_id = $1 AND state IN ('ready', 'pending')",
    )
    .bind(source_id)
    .fetch_all(&mut **tx)
    .await?;
    apply_withdrawal(tx, source_id, Some(generation + 1), &ids).await?;
    sqlx::query(
        "UPDATE sources SET active_revision_id = NULL, retirement_confirmed = false WHERE id = $1",
    )
    .bind(source_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn confirm_source_retirement(tx: &mut Tx<'_>, source_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sources SET retirement_confirmed = true WHERE id = $1")
        .bind(source_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn apply_withdrawal(
    tx: &mut Tx<'_>,
    source_id: i64,
    generation: Option<i64>,
    revision_ids: &[i64],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE sources SET generation = GREATEST(generation, $2),
             active_revision_id = CASE WHEN active_revision_id = ANY($3) THEN NULL ELSE active_revision_id END
         WHERE id = $1",
    )
    .bind(source_id)
    .bind(generation)
    .bind(revision_ids)
    .execute(&mut **tx)
    .await?;
    sqlx::query("UPDATE revisions SET state = 'withdrawn', hidden_at = now() WHERE id = ANY($1)")
        .bind(revision_ids)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "UPDATE operations SET state = 'failed', failure_code = 'withdrawn', failure_retryable = false,
             updated_at = now()
         WHERE revision_id = ANY($1) AND state = 'pending'",
    )
    .bind(revision_ids)
    .execute(&mut **tx)
    .await?;
    sqlx::query("DELETE FROM jobs WHERE revision_id = ANY($1)")
        .bind(revision_ids)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn insert_generation(
    tx: &mut Tx<'_>,
    scope_id: i64,
    spec: &ProfileSpec,
    state: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO index_generations (scope_id, profile, dimensions, state, activated_at)
         VALUES ($1, $2, $3, $4, CASE WHEN $4 = 'active' THEN now() END) RETURNING id",
    )
    .bind(scope_id)
    .bind(&spec.profile)
    .bind(spec.dimensions as i32)
    .bind(state)
    .fetch_one(&mut **tx)
    .await
}

async fn delete_generation(tx: &mut Tx<'_>, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM index_generations WHERE id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn insert_vectors(
    conn: &mut PgConnection,
    generation_id: i64,
    passage_ids: &[i64],
    vectors: &[Vec<f32>],
) -> Result<(), sqlx::Error> {
    let texts: Vec<String> = vectors.iter().map(|v| to_pgvector(v)).collect();
    sqlx::query(
        "INSERT INTO passage_vectors (generation_id, passage_id, embedding)
         SELECT $1, t.id, t.embedding::vector FROM unnest($2::bigint[], $3::text[]) AS t(id, embedding)
         ON CONFLICT (generation_id, passage_id) DO NOTHING",
    )
    .bind(generation_id)
    .bind(passage_ids)
    .bind(&texts)
    .execute(conn)
    .await?;
    Ok(())
}
