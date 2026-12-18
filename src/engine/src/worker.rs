//! Background work: indexing publications, rebuilding generations, checking the route and purging.

use std::{sync::Arc, time::Duration};

use tokio::sync::watch;

use crate::{
    Engine,
    embeddings::{EmbedError, PROBE_MIN_SIMILARITY, RouteState, similarity},
    store::{Finalize, Job, JobKind},
};

/// A job leased this many times without finishing is treated as a crash loop.
const MAX_ATTEMPTS: i32 = 5;
const ROUTE_CHECK_INTERVAL: Duration = Duration::from_secs(30);
const RETRY_LATER: Duration = Duration::from_secs(30);

pub async fn run_worker(engine: Arc<Engine>, mut shutdown: watch::Receiver<bool>) {
    let cfg = &engine.config.index;
    loop {
        if *shutdown.borrow() {
            return;
        }
        match engine.store.lease_job(cfg.lease).await {
            Ok(Some(job)) => {
                let outcome = tokio::select! {
                    _ = shutdown.changed() => {
                        if let Err(err) = engine.store.release_job(&job, Duration::ZERO).await {
                            tracing::warn!(error = %err, job = job.id, "could not release a job at shutdown");
                        }
                        return;
                    }
                    outcome = process(&engine, &job) => outcome,
                };
                if let Err(err) = outcome {
                    tracing::warn!(error = %err, job = job.id, "job failed; it will run again");
                    let _ = engine.store.release_job(&job, Duration::from_secs(5)).await;
                }
            }
            Ok(None) => {
                tokio::select! {
                    _ = engine.work.notified() => {}
                    _ = tokio::time::sleep(cfg.poll_interval) => {}
                    _ = shutdown.changed() => return,
                }
            }
            Err(err) => {
                tracing::warn!(error = %err, "cannot lease jobs");
                tokio::select! {
                    _ = tokio::time::sleep(cfg.poll_interval) => {}
                    _ = shutdown.changed() => return,
                }
            }
        }
    }
}

async fn process(engine: &Engine, job: &Job) -> anyhow::Result<()> {
    match job.kind {
        JobKind::IndexRevision => index_revision(engine, job).await,
        JobKind::BuildGeneration => build_generation(engine, job).await,
    }
}

async fn index_revision(engine: &Engine, job: &Job) -> anyhow::Result<()> {
    let store = &engine.store;
    if job.attempts > MAX_ATTEMPTS {
        tracing::error!(job = job.id, "indexing kept stopping before it finished");
        return store.fail_index(job, "indexing_interrupted", true).await;
    }
    if engine.embedder.route_state() == RouteState::Changed {
        return store.fail_index(job, "embedding_route_changed", true).await;
    }
    let Some(input) = store.index_input(job).await? else {
        return Ok(());
    };
    let target = store
        .ensure_generation(job.scope_id, &engine.profile)
        .await?;
    let revision_id = job.revision_id.unwrap_or_default();

    let passages = crate::split::split(
        &input.content,
        input.media,
        engine.config.split_profile(input.media),
    );
    let passage_ids = store
        .store_passages(revision_id, &input.content, &passages)
        .await?;
    let texts: Vec<&str> = passages.iter().map(|p| p.text(&input.content)).collect();

    let mut vectors = Vec::with_capacity(texts.len());
    for chunk in texts.chunks(engine.config.embeddings.batch_size) {
        match engine.embedder.documents(chunk).await {
            Ok(batch) => vectors.extend(batch),
            Err(err) => {
                let (code, retryable) = failure(engine, &err);
                tracing::warn!(job = job.id, error = %err, code, "publication failed");
                return store.fail_index(job, code, retryable).await;
            }
        }
        if !store.extend_lease(job, engine.config.index.lease).await? {
            return Ok(());
        }
    }

    match store
        .finalize_index(job, &target, &passage_ids, &vectors)
        .await?
    {
        Finalize::Published => {
            tracing::info!(
                job = job.id,
                passages = passage_ids.len(),
                "publication is searchable"
            );
        }
        Finalize::Stale => tracing::info!(
            job = job.id,
            "publication was withdrawn or replaced while indexing"
        ),
        Finalize::Retry => store.release_job(job, Duration::from_secs(1)).await?,
    }
    Ok(())
}

fn failure(engine: &Engine, err: &EmbedError) -> (&'static str, bool) {
    match err {
        EmbedError::Unavailable { .. } => ("embeddings_unavailable", true),
        EmbedError::InputRejected(_) => ("embedding_input_rejected", false),
        EmbedError::RouteFault(_) => ("embedding_route_fault", true),
        EmbedError::Incompatible(_) => {
            engine.embedder.set_route_state(RouteState::Changed);
            ("embedding_incompatible", true)
        }
    }
}

async fn build_generation(engine: &Engine, job: &Job) -> anyhow::Result<()> {
    let store = &engine.store;
    let Some(target) = store.build_target(job, &engine.profile).await? else {
        return Ok(());
    };
    let batch = engine.config.embeddings.batch_size;
    loop {
        if engine.embedder.route_state() == RouteState::Changed {
            store.release_job(job, RETRY_LATER).await?;
            return Ok(());
        }
        let missing = store
            .missing_passages(job.scope_id, target.id, batch)
            .await?;
        if missing.is_empty() {
            if store.swap_generation(job, &target).await? {
                return Ok(());
            }
        } else {
            let ids: Vec<i64> = missing.iter().map(|(id, _)| *id).collect();
            let texts: Vec<&str> = missing.iter().map(|(_, body)| body.as_str()).collect();
            match engine.embedder.documents(&texts).await {
                Ok(vectors) => store.store_build_vectors(&target, &ids, &vectors).await?,
                Err(err) => {
                    let _ = failure(engine, &err);
                    tracing::warn!(job = job.id, error = %err, "rebuild paused");
                    store.release_job(job, RETRY_LATER).await?;
                    return Ok(());
                }
            }
        }
        if !store.extend_lease(job, engine.config.index.lease).await? {
            return Ok(());
        }
    }
}

/// Embeds the probe inputs and compares them with the vectors recorded for the profile.
pub async fn check_route(engine: &Engine) -> RouteState {
    let embedder = &engine.embedder;
    let state = match embedder.probe().await {
        Ok((document, query)) => match engine.store.profile_probes(&engine.profile.profile).await {
            Ok(None) => match engine
                .store
                .record_probes(&engine.profile.profile, &document, &query)
                .await
            {
                Ok(()) => RouteState::Verified,
                Err(err) => {
                    tracing::warn!(error = %err, "cannot record probe vectors");
                    RouteState::Unverified
                }
            },
            Ok(Some((recorded_document, recorded_query))) => {
                if similarity(&document, &recorded_document) >= PROBE_MIN_SIMILARITY
                    && similarity(&query, &recorded_query) >= PROBE_MIN_SIMILARITY
                {
                    RouteState::Verified
                } else {
                    RouteState::Changed
                }
            }
            Err(err) => {
                tracing::warn!(error = %err, "cannot read probe vectors");
                embedder.route_state()
            }
        },
        Err(EmbedError::Incompatible(reason)) => {
            tracing::error!(%reason, "embedding route replies do not match the profile");
            RouteState::Changed
        }
        Err(err) => {
            tracing::warn!(error = %err, "embedding route could not be checked");
            match embedder.route_state() {
                RouteState::Changed => RouteState::Changed,
                _ => RouteState::Unverified,
            }
        }
    };
    if state != embedder.route_state() {
        match state {
            RouteState::Changed => tracing::error!(
                profile = %engine.profile.profile,
                "the embedding route no longer matches its profile; semantic search and publication are paused"
            ),
            RouteState::Verified => {
                tracing::info!(profile = %engine.profile.profile, "embedding route verified")
            }
            RouteState::Unverified => {}
        }
    }
    embedder.set_route_state(state);
    state
}

pub async fn run_route_checks(engine: Arc<Engine>, mut shutdown: watch::Receiver<bool>) {
    loop {
        tokio::select! {
            _ = tokio::time::sleep(ROUTE_CHECK_INTERVAL) => { check_route(&engine).await; }
            _ = shutdown.changed() => return,
        }
    }
}

pub async fn run_purge(engine: Arc<Engine>, mut shutdown: watch::Receiver<bool>) {
    let Some(period) = engine.config.retention.erasure_period else {
        return;
    };
    loop {
        match engine.store.purge(period).await {
            Ok(0) => {}
            Ok(count) => tracing::info!(
                revisions = count,
                "erased hidden revisions past the erasure period"
            ),
            Err(err) => tracing::warn!(error = %err, "purge failed"),
        }
        tokio::select! {
            _ = tokio::time::sleep(engine.config.retention.purge_interval) => {}
            _ = shutdown.changed() => return,
        }
    }
}
