// Book ch. 12.3 (a binary with a library): main.rs only reads the
// settings and starts the server; the routes live in lib.rs, where tests
// can reach them too.

use std::error::Error;
use std::net::SocketAddr;

/// The port used when `PORT` is not set.
const DEFAULT_PORT: u16 = 8080;

// `Box<dyn Error>` (Book ch. 9.2): any error type fits, so `?` works on the
// parse error and on the I/O errors alike; if main returns an error, Rust
// prints it and exits with a non-zero code.
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let port = port_from_env()?;
    // 0.0.0.0: every network interface, so the service is also reachable
    // from outside a container.
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("ticket-service listening on {addr}");

    axum::serve(listener, ticket_service::app())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

// Book ch. 12.5 (environment variables): `PORT` picks the port; a value
// that is not a port number is an error, not silently ignored.
fn port_from_env() -> Result<u16, Box<dyn Error>> {
    match std::env::var("PORT") {
        Ok(value) => Ok(value
            .parse()
            .map_err(|e| format!("PORT={value} is not a port number: {e}"))?),
        Err(_) => Ok(DEFAULT_PORT),
    }
}

/// Resolves on Ctrl-C, so requests in flight finish before the exit.
async fn shutdown_signal() {
    // If the signal handler cannot be installed, the server just runs until
    // it is killed.
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}
