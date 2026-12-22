//! `claas`: the author's checks for a repository, one subcommand each. `claas lint` is the first;
//! the others join it as they move to Rust (see docs/decisions/0007-tools-in-rust.md). Each
//! subcommand calls the library's check and prints what it finds.

mod output;

use std::{
    env,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
};

use annotate_snippets::Renderer;
use claas::lint;
use clap::{Parser, Subcommand, ValueEnum};

/// How the findings are shown.
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    /// Drawn with their code on standard error, the way rustc and Cargo draw theirs, in color on
    /// a terminal unless `NO_COLOR` is set.
    Human,
    /// As GitHub workflow commands on standard output, so a GitHub Actions run shows each one on
    /// the pull request's changes.
    Github,
}

/// Checks a repository against the rules and settings its projects share.
#[derive(Parser)]
#[command(name = "claas", version)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Checks the Rust for rules Clippy has no lint for, and the Cargo, cargo-deny and typos
    /// settings against the shared ones.
    Lint {
        /// The repository's folder.
        #[arg(default_value = ".")]
        folder: PathBuf,
        /// How to show what it finds.
        #[arg(long, value_enum, default_value_t = Format::Human)]
        format: Format,
    },
}

/// The renderer for a person: in color only on a terminal, and never when `NO_COLOR` is set
/// (see no-color.org).
fn choose_renderer() -> Renderer {
    let is_colored =
        io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty());
    if is_colored {
        return Renderer::styled();
    }

    Renderer::plain()
}

fn main() -> ExitCode {
    let Command::Lint { folder, format } = Arguments::parse().command;
    let files = match lint::read_files(&folder) {
        Ok(files) => files,
        Err(error) => {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "The exit code already says the check failed, and if writing to stderr fails, there's no one left to tell."
            )]
            let _ = writeln!(io::stderr().lock(), "error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let findings = lint::check_files(&files);
    // Output that can't be written, such as to a closed pipe, fails the run: a check nobody can
    // read hasn't passed.
    let written = match format {
        Format::Human => {
            write!(
                io::stderr().lock(),
                "{}",
                output::draw(&findings, &files, &choose_renderer())
            )
        }
        Format::Github => write!(io::stdout().lock(), "{}", output::annotate(&findings)),
    };
    if written.is_err() || !findings.is_empty() {
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
