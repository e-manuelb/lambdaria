//! The IDE's terminal (M3 Task 16): an example's "Run" types the command,
//! then the recorded output line by line, then "process exited with code
//! 0". Nothing runs: the output is the one recorded in the lesson.
//!
//! The run and its HTML are plain Rust, tested on the host.

use super::html;
use crate::i18n::{Arg, Lang, t_args};

/// One line of the terminal after "Run".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TermLine {
    /// `$ <command>`.
    Command(String),
    Output(String),
    /// "process exited with code 0" (a Fluent text, in the view).
    Exit,
}

/// A line of output appears every this many milliseconds.
pub const RUN_TICK_MS: u64 = 260;

/// One run of an example: its lines and how many show so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    lines: Vec<TermLine>,
    shown: usize,
}

impl Run {
    /// Starts a run: the command shows at once (if the file has one), the
    /// rest one line per tick; with reduced motion, all at once.
    pub fn start(command: Option<&str>, output: Option<&str>, reduced_motion: bool) -> Run {
        // Book ch. 13 (iterators): `chain` joins the command, the output's
        // lines and the exit line into one list, in order.
        let lines: Vec<TermLine> = command
            .map(|c| TermLine::Command(c.to_string()))
            .into_iter()
            .chain(
                output
                    .unwrap_or_default()
                    .lines()
                    .map(|line| TermLine::Output(line.to_string())),
            )
            .chain([TermLine::Exit])
            .collect();
        let shown = if reduced_motion {
            lines.len()
        } else {
            usize::from(command.is_some())
        };
        Run { lines, shown }
    }

    /// One tick: one more line. Returns whether more are still to come.
    pub fn tick(&mut self) -> bool {
        self.shown = (self.shown + 1).min(self.lines.len());
        !self.is_done()
    }

    /// The player tapped the terminal: show it all.
    pub fn skip(&mut self) {
        self.shown = self.lines.len();
    }

    pub fn is_done(&self) -> bool {
        self.shown >= self.lines.len()
    }

    /// The lines that show so far.
    pub fn shown(&self) -> &[TermLine] {
        &self.lines[..self.shown]
    }
}

/// The terminal's body as HTML: the idle hint before "Run", then the
/// run's lines.
pub fn term_html(lang: Lang, run: Option<&Run>, file: &str) -> String {
    let mut out = String::new();
    let Some(run) = run else {
        let idle = t_args(lang, "ide-terminal-idle", &[("file", Arg::Text(file))]);
        html::open(&mut out, "div", "idle");
        html::text(&mut out, &idle);
        html::close(&mut out, "div");
        return out;
    };
    for line in run.shown() {
        // Book ch. 6 (`match` on enum variants with data): each kind of
        // line has its own look.
        match line {
            TermLine::Command(command) => {
                html::open(&mut out, "div", "cm");
                html::span(&mut out, "pr", "$ ");
                html::text(&mut out, command);
            }
            TermLine::Output(text) => {
                html::open(&mut out, "div", "");
                html::text(&mut out, text);
            }
            TermLine::Exit => {
                html::open(&mut out, "div", "ex");
                html::text(
                    &mut out,
                    &t_args(lang, "ide-exit-code", &[("code", Arg::Num(0))]),
                );
            }
        }
        html::close(&mut out, "div");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_types_output_then_exit_line() {
        let mut run = Run::start(Some("java Rtt.java"), Some("rtt = 60 ms\nok\n"), false);
        // The command at once, nothing else yet.
        assert_eq!(run.shown(), [TermLine::Command("java Rtt.java".into())]);
        assert!(!run.is_done());

        assert!(run.tick());
        assert_eq!(
            run.shown().last(),
            Some(&TermLine::Output("rtt = 60 ms".into()))
        );
        assert!(run.tick());
        assert_eq!(run.shown().last(), Some(&TermLine::Output("ok".into())));
        // The exit line comes last, and then the run is done.
        assert!(!run.tick());
        assert_eq!(run.shown().last(), Some(&TermLine::Exit));
        assert!(run.is_done());
        assert_eq!(run.shown().len(), 4);
        assert!(!run.tick(), "nothing more after the exit line");
        assert_eq!(run.shown().len(), 4);
    }

    #[test]
    fn term_html_escapes_command_and_output() {
        let run = Run::start(Some("echo <x>"), Some("a & b"), true);
        let out = term_html(Lang::En, Some(&run), "X.java");
        assert!(
            out.starts_with("<div class=\"cm\"><span class=\"pr\">$ </span>echo &lt;x&gt;</div>")
        );
        assert!(out.contains("<div>a &amp; b</div>"));
        assert!(out.contains("<div class=\"ex\">"));
        assert!(term_html(Lang::En, None, "X.java").starts_with("<div class=\"idle\">"));
    }

    #[test]
    fn run_skips_and_respects_reduced_motion() {
        let mut run = Run::start(Some("ls"), Some("a\nb"), false);
        run.skip();
        assert!(run.is_done());
        assert_eq!(run.shown().len(), 4);

        let still = Run::start(Some("ls"), Some("a"), true);
        assert!(still.is_done());

        // No recorded output: the command and the exit line.
        let empty = Run::start(Some("ls"), None, true);
        assert_eq!(
            empty.shown(),
            [TermLine::Command("ls".into()), TermLine::Exit]
        );
    }
}
