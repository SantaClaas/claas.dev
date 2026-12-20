//! Checks a repository's Rust for rules Clippy has no lint for, and fails listing what breaks
//! them. Each rule is a module with a `check` that takes a file's text.

mod conversion;

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use thiserror::Error;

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

/// Every `.rs` file under a folder, leaving out the skipped folders.
fn collect_rust_files(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), Error> {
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

            collect_rust_files(&path, files)?;
            continue;
        }

        if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }

    Ok(())
}

/// Checks every Rust file in the repository, and says whether all of them pass.
fn run() -> Result<bool, Error> {
    let mut arguments = env::args_os().skip(1);
    let Some(root) = arguments.next().map(PathBuf::from) else {
        return Err(Error::Usage);
    };
    if arguments.next().is_some() {
        return Err(Error::Usage);
    }

    let mut files = Vec::new();
    collect_rust_files(&root, &mut files)?;
    files.sort();
    let mut stderr = io::stderr().lock();
    let mut is_clean = true;
    for path in files {
        let text = fs::read_to_string(&path).map_err(|source| Error::Read {
            path: path.clone(),
            source,
        })?;
        let shown = path.strip_prefix(&root).unwrap_or(&path).display();
        for finding in conversion::check(&text) {
            is_clean = false;
            writeln!(stderr, "{shown}:{}: {}", finding.line, finding.message)?;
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
