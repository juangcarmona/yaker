use std::process::ExitCode;

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    let filter = EnvFilter::try_from_env("YAKER_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    let json = std::env::var("YAKER_LOG_FORMAT").is_ok_and(|v| v.eq_ignore_ascii_case("json"));
    if json {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .json()
            .init();
    } else {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }

    let telemetry = match tokio::task::spawn_blocking(yaker::telemetry::initialize).await {
        Ok(Ok(telemetry)) => telemetry,
        _ => {
            tracing::error!("refusing to start: invalid OpenTelemetry configuration");
            return ExitCode::from(2);
        }
    };
    let config = match yaker::config::Config::from_env() {
        Ok(config) => config,
        Err(err) => {
            tracing::error!("refusing to start: {err}");
            return ExitCode::from(2);
        }
    };
    let running = match yaker::start(config).await {
        Ok(running) => running,
        Err(err) => {
            tracing::error!("refusing to start: {err:#}");
            return ExitCode::FAILURE;
        }
    };

    stop_signal().await;
    tracing::info!("stopping");
    running.stop().await;
    if let Some(telemetry) = telemetry {
        let _ = tokio::task::spawn_blocking(move || telemetry.shutdown()).await;
    }
    ExitCode::SUCCESS
}

async fn stop_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}
