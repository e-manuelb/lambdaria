//! Entry point of the `lambdaria-server` binary.

use std::io::IsTerminal;
use std::process::ExitCode;

use lambdaria_server::{Settings, app_with, chat, config::Config, db};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

// Book ch. 17 (async): `#[tokio::main]` starts the Tokio runtime and runs the
// async `main` on it.
#[tokio::main]
async fn main() -> ExitCode {
    init_logging();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // `{error}` uses `Display`, the readable message, not `Debug`.
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the config, serves until a shutdown signal arrives, then returns.
// Book ch. 18 (trait objects): `Box<dyn Error>` holds any error type, so `?`
// works on config, I/O and server errors alike.
async fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Book ch. 9 (Result and ?): any error here returns early from `run`.
    let config = Config::from_env()?;
    // Migrations run before the server listens, so no request ever sees an
    // old schema. A failure stops the server here, with `DbError`'s message
    // (which never contains the URL).
    let pool = match &config.database_url {
        Some(url) => {
            let pool = db::connect(url).await?;
            db::migrate(&pool).await?;
            tracing::info!("database ready, migrations applied");
            Some(pool)
        }
        None => None,
    };
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    tracing::info!(addr = %listener.local_addr()?, "listening");

    let settings = Settings {
        client_origin: config.client_origin.clone(),
        login_allowlist: config.login_allowlist.clone(),
        github: config.github(),
        new_account_chat_wait: config.new_account_chat_wait,
        ..Settings::default()
    };
    // Chat messages are deleted after 30 days, once an hour (ADR 025).
    // Without a database there is nothing to purge.
    if let Some(pool) = &pool {
        chat::spawn_purge(pool.clone(), settings.message_retention);
    }
    axum::serve(listener, app_with(settings, pool))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    tracing::info!("shut down");
    Ok(())
}

/// Logs to stdout. RUST_LOG picks the level, for example `RUST_LOG=debug`;
/// the default is info.
fn init_logging() {
    let from_env = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    // The WebSocket library logs frame contents at debug and trace. Player
    // messages must never reach the logs, so its level is capped at info
    // whatever RUST_LOG says. `Targets` matches by prefix, so this also
    // covers modules such as `tungstenite::protocol`.
    let no_frame_contents = Targets::new()
        .with_default(LevelFilter::TRACE)
        .with_target("tungstenite", LevelFilter::INFO)
        .with_target("tokio_tungstenite", LevelFilter::INFO);

    let output = tracing_subscriber::fmt::layer()
        // Colours only on a terminal, not in container log files.
        .with_ansi(std::io::stdout().is_terminal())
        // A line is logged only if both filters allow it.
        .with_filter(from_env)
        .with_filter(no_frame_contents);
    tracing_subscriber::registry().with(output).init();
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
