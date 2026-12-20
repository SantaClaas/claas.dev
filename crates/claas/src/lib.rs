//! The checks behind the `claas` command, for a program that runs them itself and decides what
//! to do with what they find. The command is a thin layer over this library: each subcommand
//! calls one module's `check` and prints its findings.
//!
//! Each check is a pure function over the files it needs, such as [`lint::check_files`], which
//! takes a repository's files as paths with their text and reads nothing, so they can come from
//! anywhere: an editor's buffers, a Git commit, a test. `check` next to it reads them from a
//! folder first.
//!
//! ```no_run
//! use std::path::Path;
//!
//! let findings = claas::lint::check(Path::new("."))?;
//! for finding in &findings {
//!     eprintln!("{finding}");
//! }
//! # Ok::<(), claas::lint::Error>(())
//! ```
//!
//! The command line needs the default `cli` feature. A program that only uses the library can
//! leave it out, and with it clap: `claas = { version = "…", default-features = false }`.

pub mod lint;
