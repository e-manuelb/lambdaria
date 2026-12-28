//! Entry point of the `lambdaria-server` binary.
//!
//! ```text
//! lambdaria-server                                     serve
//! lambdaria-server import --content <dir> [--quiz <dir>] import a content version
//! lambdaria-server replay-deletions < <list>           after a restore: delete the listed accounts again
//! lambdaria-server run-retention                       run the retention job once
//! ```

use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lambdaria_server::content::import;
use lambdaria_server::content::store::ContentStore;
use lambdaria_server::{Settings, app_and_duels, config::Config, db, restore, retention};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

// Book ch. 17 (async): `#[tokio::main]` starts the Tokio runtime and runs the
// async `main` on it.
#[tokio::main]
async fn main() -> ExitCode {
    init_logging();
    // Book ch. 12 (an I/O project): `env::args` yields the program name
    // first; `skip(1)` drops it.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("error: {message}\n{USAGE}");
            // Book ch. 12: a non-zero exit code tells the shell (and the
            // deploy script) that the command failed; 2 is a usage error.
            return ExitCode::from(2);
        }
    };
    let result = match command {
        Command::Serve => run().await,
        Command::Import { content, quiz } => run_import(&content, quiz.as_deref()).await,
        Command::ReplayDeletions => run_replay().await,
        Command::RunRetention => run_retention().await,
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // `{error}` uses `Display`, the readable message, not `Debug`.
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

const USAGE: &str = "usage:
  lambdaria-server                                       serve (configured by environment variables)
  lambdaria-server import --content <dir> [--quiz <dir>] check and import the content into DATABASE_URL;
                                                         without --quiz (or with an empty folder) the
                                                         lessons are imported without the assessment
  lambdaria-server replay-deletions                      delete again the accounts listed on the standard
                                                         input, after a backup was restored into DATABASE_URL
  lambdaria-server run-retention                         delete what is past its period, once";

/// What the command line asked for.
#[derive(Debug, PartialEq)]
enum Command {
    Serve,
    Import {
        content: PathBuf,
        quiz: Option<PathBuf>,
    },
    ReplayDeletions,
    RunRetention,
}

/// Turns the arguments (without the program name) into a `Command`.
// Book ch. 12 (an I/O project): the arguments are read by hand, as
// `lambdaria-content` does: four shapes are few enough for a `match` and a
// loop, without an argument-parsing crate.
fn parse_args(args: &[String]) -> Result<Command, String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] => Ok(Command::Serve),
        ["import", rest @ ..] => {
            let (mut content, mut quiz) = (None, None);
            let mut rest = rest.iter();
            while let Some(arg) = rest.next() {
                let slot = match *arg {
                    "--content" => &mut content,
                    "--quiz" => &mut quiz,
                    other => return Err(format!("unexpected argument `{other}`")),
                };
                let value = rest
                    .next()
                    .ok_or_else(|| format!("`{arg}` needs a value"))?;
                *slot = Some(PathBuf::from(value));
            }
            Ok(Command::Import {
                content: content.ok_or("missing `--content <dir>`")?,
                quiz,
            })
        }
        ["replay-deletions"] => Ok(Command::ReplayDeletions),
        ["run-retention"] => Ok(Command::RunRetention),
        ["replay-deletions" | "run-retention", extra, ..] => {
            Err(format!("unexpected argument `{extra}`"))
        }
        [command, ..] => Err(format!("unknown command `{command}`")),
    }
}

/// `import`: connects with `DATABASE_URL`, runs the migrations and imports
/// the content. "Open in Atlas" links use `LAMBDARIA_ATLAS_BASE_URL` when it
/// is set (spec 6.5).
async fn run_import(content: &Path, quiz: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
    let pool = command_pool().await?;
    let atlas_base = std::env::var("LAMBDARIA_ATLAS_BASE_URL")
        .ok()
        .filter(|base| !base.is_empty());
    import::run(&pool, content, quiz, atlas_base.as_deref()).await?;
    Ok(())
}

/// `replay-deletions`: reads the list of deleted accounts from the standard
/// input and deletes them again (docs/deploy.md, "Restoring a backup").
async fn run_replay() -> Result<(), Box<dyn std::error::Error>> {
    // The whole list before the database, so that one cut short by a failed
    // read changes nothing.
    let mut list = String::new();
    std::io::stdin().read_to_string(&mut list)?;
    let pool = command_pool().await?;
    let done = restore::replay_deletions(&pool, &list).await?;
    tracing::info!(
        listed = done.listed,
        deleted = done.deleted,
        "deletions replayed"
    );
    Ok(())
}

/// `run-retention`: the hourly job, once, now.
async fn run_retention() -> Result<(), Box<dyn std::error::Error>> {
    let pool = command_pool().await?;
    let outcomes = retention::run(&pool, retention::LIMIT).await;
    if outcomes.iter().any(|outcome| outcome.failed) {
        return Err("a retention rule did not finish; run it again".into());
    }
    Ok(())
}

/// The database of an operator's command, with the migrations applied: a
/// restored backup may be from before the newest ones.
async fn command_pool() -> Result<sqlx::PgPool, Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let Some(url) = &config.database_url else {
        return Err("this command needs DATABASE_URL".into());
    };
    let pool = db::connect(url).await?;
    db::migrate(&pool).await?;
    Ok(pool)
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
    // The active content version, loaded once; without a database, or
    // with nothing imported, lessons are off.
    let catalog = match &pool {
        Some(pool) => ContentStore::load_active(pool).await,
        None => None,
    };
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    tracing::info!(addr = %listener.local_addr()?, "listening");

    let settings = Settings {
        client_origin: config.client_origin.clone(),
        login_allowlist: config.login_allowlist.clone(),
        owners: config.owners.clone(),
        hold_keys: config.hold_keys.clone(),
        github: config.github(),
        new_account_chat_wait: config.new_account_chat_wait,
        new_account_needs_lesson: config.new_account_needs_lesson,
        review_day: config.review_day,
        github_api_url: config.github_api_url.clone(),
        ..Settings::default()
    };
    // What is past its period is deleted once an hour (ADR 048). Without a
    // database there is nothing to delete.
    if let Some(pool) = &pool {
        retention::spawn(pool.clone());
    }
    let (app, duels) = app_and_duels(settings, pool, catalog);
    axum::serve(listener, app)
        // The duels going on end before the connections close, so both
        // players of each read that it was cancelled.
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            duels.shut_down().await;
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn parses_the_commands() {
        assert_eq!(parse_args(&args(&[])), Ok(Command::Serve));
        assert_eq!(
            parse_args(&args(&["import", "--content", "c"])),
            Ok(Command::Import {
                content: "c".into(),
                quiz: None
            })
        );
        assert_eq!(
            parse_args(&args(&["import", "--quiz", "q", "--content", "c"])),
            Ok(Command::Import {
                content: "c".into(),
                quiz: Some("q".into())
            })
        );
        assert!(parse_args(&args(&["import"])).is_err());
        assert!(parse_args(&args(&["import", "--quiz", "q"])).is_err());
        assert!(parse_args(&args(&["import", "--content"])).is_err());
        assert!(parse_args(&args(&["import", "--content", "c", "--json"])).is_err());
        assert!(parse_args(&args(&["serve"])).is_err());
        for (name, command) in [
            ("replay-deletions", Command::ReplayDeletions),
            ("run-retention", Command::RunRetention),
        ] {
            assert_eq!(parse_args(&args(&[name])), Ok(command));
            assert!(parse_args(&args(&[name, "list.csv"])).is_err());
        }
    }
}
