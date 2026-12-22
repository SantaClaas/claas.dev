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
mod reason;
mod table;
mod typos;

use std::{
    borrow::Borrow,
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    fs, io,
    num::NonZeroUsize,
    ops::Range,
    path::{Component, Path, PathBuf},
    str::FromStr,
};

use ra_ap_syntax::{Edition, SourceFile, TextRange};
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

/// One of the tool's rules, by its name, such as `claas::dyn_trait`. The rules on Rust code are
/// the ones an expectation can name; the others check a project's settings files against the
/// shared ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rule {
    /// A type's own function that only turns one value into the type, and can fail, is a
    /// conversion: a `TryFrom` or a `FromStr`. One that can't be, such as a `const fn` that a
    /// constant calls, which a trait's method can't be yet, says so with
    /// `#[cfg_attr(claas, expect(claas::conversion, reason = "…"))]`.
    Conversion,
    /// A trait object only where it's needed: one that is says why with
    /// `#[cfg_attr(claas, expect(claas::dyn_trait, reason = "…"))]` on the item it's in.
    DynTrait,
    /// An expectation in Rust code names one of the rules on Rust code, says why, and still covers
    /// a finding, the way rustc reports an unfulfilled `#[expect]`. It can't be expected itself.
    Expectation,
    /// A project's Cargo lints are at least as strict as the shared ones, and every crate in a
    /// workspace takes the workspace's. One set weaker says why in
    /// `[workspace.metadata.claas.weaker-lints]`.
    LintLevels,
    /// A repository with Rust has a `deny.toml` that keeps the shared cargo-deny settings. One set
    /// weaker, or a list entry the shared list doesn't have, says why in
    /// `[workspace.metadata.claas.weaker-deny]`.
    DenySettings,
    /// Every exception in a project's typos settings says why in a comment.
    TyposReasons,
}

impl Rule {
    /// Every rule: the ones on Rust code, the one on their expectations, then the ones on settings
    /// files.
    pub const ALL: [Self; 6] = [
        Self::Conversion,
        Self::DynTrait,
        Self::Expectation,
        Self::LintLevels,
        Self::DenySettings,
        Self::TyposReasons,
    ];

    /// The rules on Rust code, which an expectation in the code can name.
    pub const CODE: [Self; 2] = [Self::Conversion, Self::DynTrait];

    /// The rule's name, such as `claas::conversion`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Conversion => "claas::conversion",
            Self::DynTrait => "claas::dyn_trait",
            Self::Expectation => "claas::expectation",
            Self::LintLevels => "claas::lint_levels",
            Self::DenySettings => "claas::deny_settings",
            Self::TyposReasons => "claas::typos_reasons",
        }
    }
}

impl Display for Rule {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// A name that isn't one of the tool's rules.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("`{0}` isn't one of the tool's rules")]
pub struct UnknownRule(String);

impl FromStr for Rule {
    type Err = UnknownRule;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|rule| rule.name() == name)
            .ok_or_else(|| UnknownRule(name.to_owned()))
    }
}

/// A path inside a repository, relative to its folder: only names, without a root, a drive, `..`
/// or `.`, so the same file always has the same path. [`RelativePath::try_from`] makes one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelativePath(PathBuf);

/// A path that isn't inside a repository's folder, or is empty.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{} isn't a path inside the repository", .0.display())]
pub struct NotRelative(PathBuf);

impl RelativePath {
    /// The path, to join to the repository's folder or to show.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl TryFrom<&Path> for RelativePath {
    type Error = NotRelative;

    /// Leaves out `.`, and refuses a root, a drive, `..` and an empty path.
    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        let mut relative = PathBuf::new();
        for component in path.components() {
            match component {
                Component::Normal(name) => relative.push(name),
                Component::CurDir => {}
                Component::Prefix(_) | Component::RootDir | Component::ParentDir => {
                    return Err(NotRelative(path.to_path_buf()));
                }
            }
        }
        if relative.as_os_str().is_empty() {
            return Err(NotRelative(path.to_path_buf()));
        }

        Ok(Self(relative))
    }
}

impl TryFrom<&str> for RelativePath {
    type Error = NotRelative;

    fn try_from(path: &str) -> Result<Self, Self::Error> {
        Self::try_from(Path::new(path))
    }
}

impl Borrow<Path> for RelativePath {
    fn borrow(&self) -> &Path {
        &self.0
    }
}

impl Display for RelativePath {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.display().fmt(formatter)
    }
}

/// Where in the repository a finding is.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Place {
    /// The repository as a whole, such as for a settings file it doesn't have.
    Repository,
    /// A file as a whole, such as a settings file.
    File {
        /// The file.
        path: RelativePath,
    },
    /// Code in a file.
    Code {
        /// The file.
        path: RelativePath,
        /// The line, from 1.
        line: NonZeroUsize,
        /// The column in the line, from 1 and counted in characters.
        column: NonZeroUsize,
        /// The code the finding is about, as a byte range in the file's text.
        span: Range<usize>,
    },
}

impl Place {
    /// The file the place is in, unless it's the whole repository.
    #[must_use]
    pub const fn path(&self) -> Option<&RelativePath> {
        match self {
            Self::Repository => None,
            Self::File { path } | Self::Code { path, .. } => Some(path),
        }
    }

    /// Code in a file, placed by the span and line a report gives.
    fn locate(path: &RelativePath, text: &str, span: TextRange, line: NonZeroUsize) -> Self {
        let start = usize::from(span.start());
        let line_start = text
            .get(..start)
            .and_then(|before| before.rfind('\n'))
            .map_or(0, |newline| newline.saturating_add(1));
        let column = NonZeroUsize::MIN.saturating_add(
            text.get(line_start..start)
                .map_or(0, |before| before.chars().count()),
        );
        Self::Code {
            path: path.clone(),
            line,
            column,
            span: start..usize::from(span.end()),
        }
    }
}

/// Something in the repository that breaks a rule. Its [`Display`] is one line, the way
/// compilers and editors write a place: `file:line:column: message`, `file: message`, or the
/// message alone.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Finding {
    /// The rule that found it.
    pub rule: Rule,
    /// Where it is.
    pub place: Place,
    /// What's wrong, and how to fix it or say why it's needed.
    pub message: String,
}

impl Finding {
    /// A finding of a rule about a whole file.
    fn new(rule: Rule, path: &RelativePath, message: String) -> Self {
        Self {
            rule,
            place: Place::File { path: path.clone() },
            message,
        }
    }
}

impl Display for Finding {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match &self.place {
            Place::Repository => write!(formatter, "{}", self.message),
            Place::File { path } => write!(formatter, "{path}: {}", self.message),
            Place::Code {
                path, line, column, ..
            } => write!(formatter, "{path}:{line}:{column}: {}", self.message),
        }
    }
}

/// Folders that hold no Rust of the repository's own: build output, Git's and npm's.
const SKIPPED_FOLDERS: [&str; 3] = ["target", ".git", "node_modules"];

/// Where cargo-deny looks for its settings, in its own order.
const DENY_FILES: [&str; 3] = ["deny.toml", ".deny.toml", ".cargo/deny.toml"];

/// Where typos looks for its settings, in its own order.
const TYPOS_FILES: [&str; 3] = ["typos.toml", "_typos.toml", ".typos.toml"];

/// A repository's files, by their path inside it, with their text.
pub type Files = BTreeMap<RelativePath, String>;

/// The first of some files at the repository's top that it has.
fn find_first<'files>(
    files: &'files Files,
    names: &[&str],
) -> Option<(&'files RelativePath, &'files str)> {
    names.iter().find_map(|name| {
        files
            .get_key_value(Path::new(name))
            .map(|(path, text)| (path, text.as_str()))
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
            findings.push(Finding::new(Rule::DenySettings, path, finding.message));
        }
    } else if manifest.is_some() {
        findings.push(Finding {
            rule: Rule::DenySettings,
            place: Place::Repository,
            message: "deny.toml is missing: a repository with Rust checks its dependencies with cargo-deny, with the shared settings (see shared-deny.toml in claas).".to_owned(),
        });
    }

    if let Some((path, text)) = find_first(files, &TYPOS_FILES) {
        for finding in typos::check(text) {
            findings.push(Finding::new(Rule::TyposReasons, path, finding.message));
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
    let is_manifest = |path: &RelativePath| {
        path.as_path()
            .file_name()
            .is_some_and(|name| name == "Cargo.toml")
    };
    for (path, text) in files.iter().filter(|(path, _)| is_manifest(path)) {
        let is_root = path.as_path() == Path::new("Cargo.toml");
        for finding in lint_level::check(text, is_root) {
            findings.push(Finding::new(Rule::LintLevels, path, finding.message));
        }
    }

    let is_source = |path: &RelativePath| {
        path.as_path()
            .extension()
            .is_some_and(|extension| extension == "rs")
    };
    for (path, text) in files.iter().filter(|(path, _)| is_source(path)) {
        let file = SourceFile::parse(text, Edition::Edition2024).tree();
        let mut rule_findings = conversion::check(&file, text);
        rule_findings.extend(dyn_trait::check(&file, text));
        for report in expectation::apply(&file, text, rule_findings) {
            findings.push(Finding {
                rule: report.rule,
                place: Place::locate(path, text, report.span, report.line),
                message: report.message,
            });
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

        // A path the walk found under the folder is always inside it.
        let Ok(relative) = RelativePath::try_from(path.strip_prefix(root).unwrap_or(&path)) else {
            continue;
        };
        files.insert(relative, read(&path)?);
    }

    Ok(())
}

/// Reads the files [`check_files`] checks from the repository in `root`.
///
/// That's every `.rs` file and `Cargo.toml`, leaving out build output, Git's and npm's folders,
/// and the cargo-deny and typos settings. A program that shows the findings with their code gets
/// the text from here.
///
/// # Errors
///
/// When a folder or file in the repository can't be read.
pub fn read_files(root: &Path) -> Result<Files, Error> {
    let mut files = Files::new();
    read_sources(root, root, &mut files)?;
    for name in DENY_FILES.into_iter().chain(TYPOS_FILES) {
        let path = root.join(name);
        // The settings files' names are paths inside the repository.
        let Ok(relative) = RelativePath::try_from(name) else {
            continue;
        };
        if path.is_file() {
            files.insert(relative, read(&path)?);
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

    fn create_path(path: &str) -> RelativePath {
        RelativePath::try_from(path).expect("the test's path is inside the repository")
    }

    fn create_files(entries: &[(&str, &str)]) -> Files {
        entries
            .iter()
            .map(|(path, text)| (create_path(path), (*text).to_owned()))
            .collect()
    }

    const HANDLERS: &str = "struct Handlers {\n    list: Vec<Box<dyn Fn()>>,\n}\n";

    #[test]
    fn names_each_rule_as_an_expectation_does() {
        let names: Vec<String> = Rule::ALL.iter().map(ToString::to_string).collect();
        assert_eq!(
            names,
            [
                "claas::conversion",
                "claas::dyn_trait",
                "claas::expectation",
                "claas::lint_levels",
                "claas::deny_settings",
                "claas::typos_reasons",
            ]
        );
        for rule in Rule::ALL {
            assert_eq!(rule.name().parse(), Ok(rule));
        }
        assert_eq!(
            "claas::dyn".parse::<Rule>(),
            Err(UnknownRule("claas::dyn".to_owned()))
        );
    }

    #[test]
    fn keeps_only_the_names_of_a_relative_path() {
        assert_eq!(
            create_path("./src/./main.rs").as_path(),
            Path::new("src/main.rs")
        );
        assert_eq!(create_path("./deny.toml").as_path(), Path::new("deny.toml"));
    }

    #[test]
    fn refuses_a_path_outside_the_repository() {
        for path in [
            "",
            ".",
            "/etc/passwd",
            "../other/Cargo.toml",
            "src/../../x.rs",
        ] {
            assert!(RelativePath::try_from(path).is_err(), "{path}");
        }
    }

    #[test]
    fn shows_a_rust_finding_with_its_file_line_and_column() {
        let finding = Finding {
            rule: Rule::Conversion,
            place: Place::Code {
                path: create_path("src/main.rs"),
                line: NonZeroUsize::new(12).expect("not 0"),
                column: NonZeroUsize::new(5).expect("not 0"),
                span: 200..202,
            },
            message: "Not a conversion.".to_owned(),
        };
        assert_eq!(
            finding.to_string(),
            format!(
                "{}:12:5: Not a conversion.",
                Path::new("src/main.rs").display()
            )
        );
    }

    #[test]
    fn shows_a_settings_finding_with_its_file() {
        let finding = Finding::new(
            Rule::DenySettings,
            &create_path("deny.toml"),
            "Weaker.".to_owned(),
        );
        assert_eq!(finding.to_string(), "deny.toml: Weaker.");
    }

    #[test]
    fn shows_a_missing_file_by_its_message() {
        let finding = Finding {
            rule: Rule::DenySettings,
            place: Place::Repository,
            message: "deny.toml is missing.".to_owned(),
        };
        assert_eq!(finding.to_string(), "deny.toml is missing.");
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
            findings
                .iter()
                .any(|finding| finding.place == Place::Repository
                    && finding.rule == Rule::DenySettings
                    && finding.message.starts_with("deny.toml is missing")),
            "{findings:?}"
        );
    }

    #[test]
    fn finds_deny_settings_written_with_a_leading_dot() {
        let files = create_files(&[
            ("Cargo.toml", "[package]\nname = \"tool\"\n"),
            ("./deny.toml", ""),
        ]);
        let findings = check_files(&files);
        assert!(
            findings
                .iter()
                .all(|finding| !finding.message.starts_with("deny.toml is missing")),
            "{findings:?}"
        );
    }

    #[test]
    fn finds_a_rule_broken_in_a_rust_file_by_its_place() {
        let files = create_files(&[("src/handlers.rs", HANDLERS)]);
        let findings = check_files(&files);
        assert_eq!(findings.len(), 1, "{findings:?}");
        let finding = &findings[0];
        assert_eq!(finding.rule, Rule::DynTrait);
        let Place::Code {
            path,
            line,
            column,
            span,
        } = &finding.place
        else {
            panic!("not in code: {finding:?}");
        };
        assert_eq!(path, &create_path("src/handlers.rs"));
        assert_eq!((line.get(), column.get()), (2, 19));
        assert_eq!(HANDLERS.get(span.clone()), Some("dyn"));
    }

    #[test]
    fn counts_the_column_in_characters() {
        let files = create_files(&[(
            "src/handlers.rs",
            "/// Größe.\nstruct Handlers { ä: Box<dyn Fn()> }\n",
        )]);
        let findings = check_files(&files);
        assert_eq!(findings.len(), 1, "{findings:?}");
        let Place::Code { line, column, .. } = &findings[0].place else {
            panic!("not in code: {findings:?}");
        };
        assert_eq!((line.get(), column.get()), (2, 26));
    }

    #[test]
    fn leaves_other_files_alone() {
        let files = create_files(&[("README.md", "Uses `dyn Fn()` in its example.")]);
        assert_eq!(check_files(&files), Vec::new());
    }
}
