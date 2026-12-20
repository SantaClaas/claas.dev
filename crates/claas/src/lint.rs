//! What `claas lint` checks, and [`check`], which returns what breaks it.
//!
//! It checks a repository's Rust for rules Clippy has no lint for, its Cargo lints and cargo-deny
//! settings against the shared ones, and that its typos exceptions say why. Each rule is a module
//! with a `check` that takes a file's text.

mod conversion;
mod deny;
mod dyn_trait;
mod exception;
mod expectation;
mod lint_level;
mod table;
mod typos;

use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    fs, io,
    path::{Path, PathBuf},
};

use ra_ap_syntax::{Edition, SourceFile};
use thiserror::Error;
use toml_edit::DocumentMut;

/// Why [`check`] couldn't read a repository.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// A folder or file couldn't be read.
    #[error("could not read {path}: {source}")]
    Read {
        /// The folder or file.
        path: PathBuf,
        /// What reading it failed with.
        #[source]
        source: io::Error,
    },
}

/// Something in the repository that breaks a rule. Its [`Display`] is the line the command
/// prints: `file:line: message`, `file: message`, or the message alone.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Finding {
    /// The file, relative to the repository's folder, or `None` when a file is missing.
    pub path: Option<PathBuf>,
    /// The line in the file, for a rule on Rust code.
    pub line: Option<usize>,
    /// What's wrong, and how to fix it or say why it's needed.
    pub message: String,
}

impl Finding {
    fn new(path: &Path, line: Option<usize>, message: String) -> Self {
        Self {
            path: Some(path.to_path_buf()),
            line,
            message,
        }
    }
}

impl Display for Finding {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Some(path) = &self.path else {
            return write!(formatter, "{}", self.message);
        };
        let Some(line) = self.line else {
            return write!(formatter, "{}: {}", path.display(), self.message);
        };
        write!(formatter, "{}:{line}: {}", path.display(), self.message)
    }
}

/// Folders that hold no Rust of the repository's own: build output, Git's and npm's.
const SKIPPED_FOLDERS: [&str; 3] = ["target", ".git", "node_modules"];

/// The rules on Rust code, by the names an expectation gives them.
const RULES: [&str; 2] = [conversion::RULE, dyn_trait::RULE];

/// Where cargo-deny looks for its settings, in its own order.
const DENY_FILES: [&str; 3] = ["deny.toml", ".deny.toml", ".cargo/deny.toml"];

/// Where typos looks for its settings, in its own order.
const TYPOS_FILES: [&str; 3] = ["typos.toml", "_typos.toml", ".typos.toml"];

/// A repository's files, by their path relative to its folder, with their text.
pub type Files = BTreeMap<PathBuf, String>;

/// The first of some files at the repository's top that it has.
fn find_first<'files>(files: &'files Files, names: &[&str]) -> Option<(&'files Path, &'files str)> {
    names.iter().find_map(|name| {
        files
            .get_key_value(Path::new(name))
            .map(|(path, text)| (path.as_path(), text.as_str()))
    })
}

/// Checks the settings files at the repository's top: cargo-deny's, which a repository with Rust
/// has to have, and typos'.
fn check_settings(files: &Files, findings: &mut Vec<Finding>) {
    let manifest = files.get(Path::new("Cargo.toml"));
    if let Some((path, deny_text)) = find_first(files, &DENY_FILES) {
        let manifest = manifest.and_then(|text| text.parse::<DocumentMut>().ok());
        let section = manifest
            .as_ref()
            .filter(|manifest| manifest.get("workspace").is_none())
            .map_or("workspace", |_| "package");
        let reasons = manifest
            .as_ref()
            .and_then(|manifest| exception::find(manifest, section))
            .and_then(|metadata| metadata.get(deny::REASONS).and_then(table::read));
        let reasons_place = format!("{}.{}", exception::describe(section), deny::REASONS);
        for finding in deny::check(deny_text, reasons.as_ref(), &reasons_place) {
            findings.push(Finding::new(path, None, finding.message));
        }
    } else if manifest.is_some() {
        findings.push(Finding {
            path: None,
            line: None,
            message: "deny.toml is missing: a repository with Rust checks its dependencies with cargo-deny, with the shared settings (see shared-deny.toml in claas).".to_owned(),
        });
    }

    if let Some((path, text)) = find_first(files, &TYPOS_FILES) {
        for finding in typos::check(text) {
            findings.push(Finding::new(path, None, finding.message));
        }
    }
}

/// Checks a repository's files and returns what breaks the rules, without reading anything.
///
/// The findings come first for the settings files, then for each Cargo manifest and each Rust file,
/// in the order of their paths. An empty list means the repository passes.
///
/// `files` holds every `.rs` file and `Cargo.toml` of the repository and
/// its settings files at the top (`deny.toml` and `typos.toml`, in any place cargo-deny and typos
/// look), by their path relative to the repository's folder. Any other file in it is left alone.
#[must_use]
pub fn check_files(files: &Files) -> Vec<Finding> {
    let mut findings = Vec::new();
    check_settings(files, &mut findings);
    let is_manifest = |path: &Path| path.file_name().is_some_and(|name| name == "Cargo.toml");
    for (path, text) in files.iter().filter(|(path, _)| is_manifest(path)) {
        let is_root = path == Path::new("Cargo.toml");
        for finding in lint_level::check(text, is_root) {
            findings.push(Finding::new(path, None, finding.message));
        }
    }

    let is_source = |path: &Path| path.extension().is_some_and(|extension| extension == "rs");
    for (path, text) in files.iter().filter(|(path, _)| is_source(path)) {
        let file = SourceFile::parse(text, Edition::Edition2024).tree();
        let mut rule_findings = conversion::check(&file, text);
        rule_findings.extend(dyn_trait::check(&file, text));
        for report in expectation::apply(&file, text, rule_findings, &RULES) {
            findings.push(Finding::new(path, Some(report.line), report.message));
        }
    }

    findings
}

/// Reads a file the rules check.
fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads every `.rs` file and `Cargo.toml` under a folder into `files`, leaving out the skipped
/// folders.
fn read_sources(root: &Path, folder: &Path, files: &mut Files) -> Result<(), Error> {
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

            read_sources(root, &path, files)?;
            continue;
        }

        let is_manifest = path.file_name().is_some_and(|name| name == "Cargo.toml");
        let is_source = path.extension().is_some_and(|extension| extension == "rs");
        if !is_manifest && !is_source {
            continue;
        }

        let relative = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        files.insert(relative, read(&path)?);
    }

    Ok(())
}

/// Reads the files [`check_files`] checks from the repository in `root`.
fn read_files(root: &Path) -> Result<Files, Error> {
    let mut files = Files::new();
    read_sources(root, root, &mut files)?;
    for name in DENY_FILES.iter().chain(&TYPOS_FILES) {
        let path = root.join(name);
        if path.is_file() {
            files.insert(PathBuf::from(name), read(&path)?);
        }
    }

    Ok(files)
}

/// Reads the repository in `root` and checks it with [`check_files`].
///
/// # Errors
///
/// When a folder or file in the repository can't be read.
pub fn check(root: &Path) -> Result<Vec<Finding>, Error> {
    read_files(root).map(|files| check_files(&files))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_a_rust_finding_with_its_file_and_line() {
        let finding = Finding::new(
            Path::new("src/main.rs"),
            Some(12),
            "Not a conversion.".to_owned(),
        );
        assert_eq!(finding.path, Some(PathBuf::from("src/main.rs")));
        assert_eq!(
            finding.to_string(),
            format!(
                "{}:12: Not a conversion.",
                Path::new("src/main.rs").display()
            )
        );
    }

    #[test]
    fn shows_a_settings_finding_with_its_file() {
        let finding = Finding::new(Path::new("deny.toml"), None, "Weaker.".to_owned());
        assert_eq!(finding.to_string(), "deny.toml: Weaker.");
    }

    #[test]
    fn shows_a_missing_file_by_its_message() {
        let finding = Finding {
            path: None,
            line: None,
            message: "deny.toml is missing.".to_owned(),
        };
        assert_eq!(finding.to_string(), "deny.toml is missing.");
    }

    fn create_files(entries: &[(&str, &str)]) -> Files {
        entries
            .iter()
            .map(|(path, text)| (PathBuf::from(path), (*text).to_owned()))
            .collect()
    }

    #[test]
    fn passes_files_without_rust() {
        assert_eq!(check_files(&Files::new()), Vec::new());
    }

    #[test]
    fn asks_a_repository_with_rust_for_its_deny_settings() {
        let files = create_files(&[("Cargo.toml", "[package]\nname = \"tool\"\n")]);
        let findings = check_files(&files);
        assert!(
            findings.iter().any(|finding| finding.path.is_none()
                && finding.message.starts_with("deny.toml is missing")),
            "{findings:?}"
        );
    }

    #[test]
    fn finds_a_rule_broken_in_a_rust_file_by_its_path_and_line() {
        let files = create_files(&[(
            "src/handlers.rs",
            "struct Handlers {\n    list: Vec<Box<dyn Fn()>>,\n}\n",
        )]);
        let findings = check_files(&files);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].path, Some(PathBuf::from("src/handlers.rs")));
        assert_eq!(findings[0].line, Some(2));
    }

    #[test]
    fn leaves_other_files_alone() {
        let files = create_files(&[("README.md", "Uses `dyn Fn()` in its example.")]);
        assert_eq!(check_files(&files), Vec::new());
    }
}
