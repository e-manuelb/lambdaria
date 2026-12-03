//! Entry point of the `lambdaria-server` binary.

use lambdaria_server::{app, config::Config};
use tracing_subscriber::EnvFilter;

// Book ch. 17 (async): `#[tokio::main]` starts the Tokio runtime and runs the
// async `main` on it.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // RUST_LOG picks the log level, for example `RUST_LOG=debug`; the
    // default is info.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    // Book ch. 9 (Result and ?): any error here ends `main` with that error,
    // and Rust prints it and exits with a non-zero code.
    // `Box<dyn Error>` (ch. 17, trait objects) holds any error type.
    let config = Config::from_env()?;
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    tracing::info!(addr = %listener.local_addr()?, "listening");

    axum::serve(listener, app())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    tracing::info!("shut down");
    Ok(())
}

/// Completes when the process receives Ctrl-C or SIGTERM (what Docker sends
/// on `docker stop`), so in-flight requests can finish before exiting.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for Ctrl-C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };
    // Other platforms have no SIGTERM: a future that never completes.
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    // Book ch. 17 (async): `select!` waits for whichever future finishes
    // first and drops the other one.
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
