//! Checks a repository's Rust for rules Clippy has no lint for, its Cargo lints and cargo-deny
//! settings against the shared ones, and that its typos exceptions say why, and fails listing what
//! breaks them. Each rule is a module with a `check` that takes a file's text.

mod conversion;
mod deny;
mod dyn_trait;
mod exception;
mod expectation;
mod lint_level;
mod table;
mod typos;

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use ra_ap_syntax::{Edition, SourceFile};
use thiserror::Error;
use toml_edit::DocumentMut;

#[derive(Debug, Error)]
enum Error {
    #[error("usage: claas-dev-lint <repository-folder>")]
    Usage,
    #[error("could not read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("could not write to standard error: {0}")]
    Output(#[from] io::Error),
}

/// Folders that hold no Rust of the repository's own: build output, Git's and npm's.
const SKIPPED_FOLDERS: [&str; 3] = ["target", ".git", "node_modules"];

/// The files the rules read: Rust sources and Cargo manifests.
#[derive(Default)]
struct Files {
    sources: Vec<PathBuf>,
    manifests: Vec<PathBuf>,
}

/// Every `.rs` file and `Cargo.toml` under a folder, leaving out the skipped folders.
fn collect_files(folder: &Path, files: &mut Files) -> Result<(), Error> {
    let entries = fs::read_dir(folder).map_err(|source| Error::Read {
        path: folder.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let path = entry
            .map_err(|source| Error::Read {
                path: folder.to_path_buf(),
                source,
            })?
            .path();
        if path.is_dir() {
            if path
                .file_name()
                .is_some_and(|name| SKIPPED_FOLDERS.iter().any(|skipped| name == *skipped))
            {
                continue;
            }

            collect_files(&path, files)?;
            continue;
        }

        if path.file_name().is_some_and(|name| name == "Cargo.toml") {
            files.manifests.push(path);
            continue;
        }

        if path.extension().is_some_and(|extension| extension == "rs") {
            files.sources.push(path);
        }
    }

    Ok(())
}

/// The rules on Rust code, by the names an expectation gives them.
const RULES: [&str; 2] = [conversion::RULE, dyn_trait::RULE];

/// Where cargo-deny looks for its settings, in its own order.
const DENY_FILES: [&str; 3] = ["deny.toml", ".deny.toml", ".cargo/deny.toml"];

/// Where typos looks for its settings, in its own order.
const TYPOS_FILES: [&str; 3] = ["typos.toml", "_typos.toml", ".typos.toml"];

/// The first of some files at the repository's top that exists.
fn find_first(root: &Path, names: &[&str]) -> Option<PathBuf> {
    names
        .iter()
        .map(|name| root.join(name))
        .find(|path| path.is_file())
}

/// Reads a file the rules check.
fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads a file that may not be there.
fn read_optional(path: &Path) -> Result<Option<String>, Error> {
    if !path.is_file() {
        return Ok(None);
    }

    read(path).map(Some)
}

/// Checks the settings files at the repository's top: cargo-deny's, which a repository with Rust
/// has to have, and typos', and says whether they pass.
fn check_settings(root: &Path, output: &mut impl Write) -> Result<bool, Error> {
    let mut is_clean = true;
    let deny_file = find_first(root, &DENY_FILES);
    if let Some(path) = &deny_file {
        let shown = path.strip_prefix(root).unwrap_or(path).display();
        let manifest = read_optional(&root.join("Cargo.toml"))?
            .and_then(|text| text.parse::<DocumentMut>().ok());
        let section = manifest
            .as_ref()
            .filter(|manifest| manifest.get("workspace").is_none())
            .map_or("workspace", |_| "package");
        let reasons = manifest
            .as_ref()
            .and_then(|manifest| exception::find(manifest, section))
            .and_then(|metadata| metadata.get(deny::REASONS).and_then(table::read));
        let reasons_place = format!("{}.{}", exception::describe(section), deny::REASONS);
        for finding in deny::check(&read(path)?, reasons.as_ref(), &reasons_place) {
            is_clean = false;
            writeln!(output, "{shown}: {}", finding.message)?;
        }
    } else if root.join("Cargo.toml").is_file() {
        is_clean = false;
        writeln!(
            output,
            "deny.toml is missing: a repository with Rust checks its dependencies with cargo-deny, with the shared settings (see shared-deny.toml in claas-dev-lint)."
        )?;
    }

    if let Some(path) = find_first(root, &TYPOS_FILES) {
        let shown = path.strip_prefix(root).unwrap_or(&path).display();
        for finding in typos::check(&read(&path)?) {
            is_clean = false;
            writeln!(output, "{shown}: {}", finding.message)?;
        }
    }

    Ok(is_clean)
}

/// Checks every Rust file in the repository and its settings files, and says whether all of them
/// pass.
fn run() -> Result<bool, Error> {
    let mut arguments = env::args_os().skip(1);
    let Some(root) = arguments.next().map(PathBuf::from) else {
        return Err(Error::Usage);
    };
    if arguments.next().is_some() {
        return Err(Error::Usage);
    }

    let mut files = Files::default();
    collect_files(&root, &mut files)?;
    files.sources.sort();
    files.manifests.sort();
    let mut stderr = io::stderr().lock();
    let mut is_clean = check_settings(&root, &mut stderr)?;
    let root_manifest = root.join("Cargo.toml");
    for path in files.manifests {
        let text = fs::read_to_string(&path).map_err(|source| Error::Read {
            path: path.clone(),
            source,
        })?;
        let shown = path.strip_prefix(&root).unwrap_or(&path).display();
        for finding in lint_level::check(&text, path == root_manifest) {
            is_clean = false;
            writeln!(stderr, "{shown}: {}", finding.message)?;
        }
    }

    for path in files.sources {
        let text = fs::read_to_string(&path).map_err(|source| Error::Read {
            path: path.clone(),
            source,
        })?;
        let shown = path.strip_prefix(&root).unwrap_or(&path).display();
        let file = SourceFile::parse(&text, Edition::Edition2024).tree();
        let mut findings = conversion::check(&file, &text);
        findings.extend(dyn_trait::check(&file, &text));
        for report in expectation::apply(&file, &text, findings, &RULES) {
            is_clean = false;
            writeln!(stderr, "{shown}:{}: {}", report.line, report.message)?;
        }
    }

    Ok(is_clean)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}
