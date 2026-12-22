pub mod api;
pub mod auth;
pub mod config;
pub mod embeddings;
pub mod error;
pub mod journal;
pub mod source;
pub mod split;
pub mod store;
pub mod telemetry;
pub mod worker;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anyhow::Context;
use tokio::{
    sync::{Notify, watch},
    task::JoinSet,
};

use crate::{
    auth::{Authenticator, Grants, Keys},
    config::Config,
    embeddings::Embedder,
    journal::Journal,
    store::{ProfileSpec, Store},
};

/// Everything a request handler or background task needs.
pub struct Engine {
    pub config: Config,
    pub store: Store,
    pub embedder: Embedder,
    pub auth: Authenticator,
    pub journal: Journal,
    pub profile: ProfileSpec,
    /// Wakes an idle worker after a publication is queued.
    pub work: Notify,
}

/// A started service. Dropping it does not stop it; call [`Running::stop`].
pub struct Running {
    pub address: SocketAddr,
    pub engine: Arc<Engine>,
    shutdown: watch::Sender<bool>,
    tasks: JoinSet<()>,
}

impl Running {
    /// Stops accepting requests, lets in-flight requests finish and returns leased jobs.
    pub async fn stop(mut self) {
        let _ = self.shutdown.send(true);
        let drain = async { while self.tasks.join_next().await.is_some() {} };
        if tokio::time::timeout(Duration::from_secs(30), drain)
            .await
            .is_err()
        {
            tracing::warn!("background work did not stop within 30 seconds");
            self.tasks.abort_all();
        }
        self.engine.store.pool().close().await;
    }
}

/// Validates the deployment, prepares storage and starts the API and background work.
pub async fn start(config: Config) -> anyhow::Result<Running> {
    let grants = Grants::load(&config.auth.grants_file).context("cannot load grants")?;
    let require_journal = config.retention.require_withdrawal_journal;
    let strict_replay = require_journal || grants.has_restricted_collections();
    let keys = Keys::load(config.auth.keys.clone())
        .await
        .context("cannot load signing keys")?;
    let auth = Authenticator::new(&config.auth, keys, grants);

    let store = Store::connect(
        config.database_url.expose(),
        config.database_max_connections,
    )
    .await
    .context("cannot connect to PostgreSQL")?;
    store.migrate().await.context("cannot migrate the schema")?;
    let profile = ProfileSpec::from_config(&config.embeddings);
    store.register_profile(&profile).await?;

    let can_create_journal = !require_journal
        && (!strict_replay || !store.has_collections().await?)
        && !store.has_source_retirements().await?;
    let journal = Journal::open(&config.retention.withdrawal_journal, can_create_journal)
        .await
        .with_context(|| {
            format!(
                "cannot open the withdrawal journal at {}",
                config.retention.withdrawal_journal.display()
            )
        })?;
    let entries = journal.read_all(strict_replay).await?;
    let reapplied = store.replay_withdrawals(&entries).await?;
    if reapplied > 0 {
        tracing::warn!(
            reapplied,
            "the database was missing withdrawals; it may have been restored from a backup"
        );
    }

    let embedder = Embedder::new(config.embeddings.clone())?;
    let engine = Arc::new(Engine {
        config,
        store,
        embedder,
        auth,
        journal,
        profile,
        work: Notify::new(),
    });

    worker::check_route(&engine).await;
    for scope_id in engine.store.indexed_scopes().await? {
        engine
            .store
            .ensure_generation(scope_id, &engine.profile)
            .await?;
    }

    let listener = tokio::net::TcpListener::bind(engine.config.bind)
        .await
        .with_context(|| format!("cannot listen on {}", engine.config.bind))?;
    let address = listener.local_addr()?;

    let (shutdown, signal) = watch::channel(false);
    let mut tasks = JoinSet::new();
    for _ in 0..engine.config.index.concurrency {
        tasks.spawn(worker::run_worker(engine.clone(), signal.clone()));
    }
    tasks.spawn(worker::run_route_checks(engine.clone(), signal.clone()));
    tasks.spawn(worker::run_purge(engine.clone(), signal.clone()));

    let app = api::router(engine.clone());
    let mut serve_signal = signal.clone();
    tasks.spawn(async move {
        let stopped = async move {
            let _ = serve_signal.wait_for(|stop| *stop).await;
        };
        if let Err(err) = axum::serve(listener, app)
            .with_graceful_shutdown(stopped)
            .await
        {
            tracing::error!(error = %err, "the HTTP server stopped");
        }
    });

    tracing::info!(%address, profile = %engine.profile.profile, "YAKER is listening");
    if engine.config.retention.erasure_period.is_none() {
        tracing::warn!(
            "YAKER_ERASURE_PERIOD is not set: withdrawn text stays stored, but search never returns it"
        );
    }
    Ok(Running {
        address,
        engine,
        shutdown,
        tasks,
    })
}
