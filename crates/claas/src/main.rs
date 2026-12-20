//! `claas`: the author's checks for a repository, one subcommand each. `claas lint` is the first;
//! the others join it as they move to Rust (see docs/decisions/0007-tools-in-rust.md). Each
//! subcommand calls the library's check and prints what it finds.

use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

use claas::lint;
use clap::{Parser, Subcommand};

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
    },
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let result = match arguments.command {
        Command::Lint { folder } => lint::check(&folder),
    };
    let mut stderr = io::stderr().lock();
    let findings = match result {
        Ok(findings) => findings,
        Err(error) => {
            let _ = writeln!(stderr, "{error}");
            return ExitCode::FAILURE;
        }
    };
    for finding in &findings {
        let _ = writeln!(stderr, "{finding}");
    }
    if findings.is_empty() {
        return ExitCode::SUCCESS;
    }

    ExitCode::FAILURE
}
