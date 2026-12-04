//! `lambdaria-content`: the content tool for CI and contributors.
//!
//! ```text
//! lambdaria-content check <content-dir>
//! lambdaria-content stats <content-dir> [--json]
//! ```

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use lambdaria_content::check;
use lambdaria_content::lesson;
use lambdaria_content::stats::Stats;

const USAGE: &str = "usage:
  lambdaria-content check <content-dir>          check the lessons; exit 1 on errors
  lambdaria-content stats <content-dir> [--json] count tracks, islands, masters, ...";

/// What the command line asked for.
#[derive(Debug, PartialEq)]
enum Command {
    Check { dir: PathBuf },
    Stats { dir: PathBuf, json: bool },
}

/// Turns the arguments (without the program name) into a `Command`.
// Book ch. 12 (an I/O project): the arguments arrive as a list of strings.
// Matching on a slice pattern reads each accepted shape of the command line
// directly; anything else is a usage error, returned as `Err` instead of
// exiting from deep inside the parser.
fn parse_args(args: &[String]) -> Result<Command, String> {
    // `as_str` on each item gives `&str`s, which string literals can match.
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check", dir] => Ok(Command::Check { dir: dir.into() }),
        ["stats", dir] => Ok(Command::Stats {
            dir: dir.into(),
            json: false,
        }),
        ["stats", dir, "--json"] | ["stats", "--json", dir] => Ok(Command::Stats {
            dir: dir.into(),
            json: true,
        }),
        [] => Err("missing command".to_string()),
        [command, ..] => Err(format!("unexpected arguments for `{command}`")),
    }
}

fn main() -> ExitCode {
    // Book ch. 12 (an I/O project): `env::args` yields the program name
    // first; `skip(1)` drops it.
    let args: Vec<String> = env::args().skip(1).collect();
    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("error: {message}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Check { dir } => run_check(dir),
        Command::Stats { dir, json } => run_stats(dir, json),
    }
}

fn run_check(dir: PathBuf) -> ExitCode {
    let report = check::run(&dir);
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }
    for error in &report.errors {
        eprintln!("error: {error}");
    }
    println!(
        "lambdaria-content check {}: {} errors, {} warnings",
        dir.display(),
        report.errors.len(),
        report.warnings.len()
    );
    if report.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_stats(dir: PathBuf, json: bool) -> ExitCode {
    let tree = match lesson::load_tree(&dir) {
        Ok(tree) => tree,
        Err(errors) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            return ExitCode::FAILURE;
        }
    };
    let rows = Stats::of(&tree).rows();
    if json {
        // The values are plain numbers and the names are fixed identifiers,
        // so the JSON can be written by hand without a JSON library.
        let fields: Vec<String> = rows
            .iter()
            .map(|(name, value)| format!("\"{name}\":{value}"))
            .collect();
        println!("{{{}}}", fields.join(","));
    } else {
        for (name, value) in rows {
            println!("{name}: {value}");
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn parses_the_commands() {
        assert_eq!(
            parse_args(&args(&["check", "content"])),
            Ok(Command::Check {
                dir: "content".into()
            })
        );
        assert_eq!(
            parse_args(&args(&["stats", "content", "--json"])),
            Ok(Command::Stats {
                dir: "content".into(),
                json: true
            })
        );
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["check"])).is_err());
        assert!(parse_args(&args(&["check", "a", "b"])).is_err());
    }
}
