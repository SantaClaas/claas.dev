//! Where a project says why it sets a shared setting weaker: `[workspace.metadata.claas-dev-lint]`
//! in its `Cargo.toml`, or `[package.metadata.claas-dev-lint]` for a single crate. Cargo leaves its
//! metadata tables to tools, as a project's release-age exceptions use them, so a reason there is
//! data the checks read, not a comment they have to tell from other comments. Each entry is a
//! table with a `reason`, so more fields, such as who agreed, can join it later.

use toml_edit::{DocumentMut, Item, TableLike};

/// The tool's own table under `metadata`.
const TABLE: &str = "claas-dev-lint";

/// The tool's metadata in a `Cargo.toml`, under `workspace` or `package`.
pub(crate) fn find<'a>(document: &'a DocumentMut, section: &str) -> Option<&'a dyn TableLike> {
    document
        .get(section)?
        .get("metadata")?
        .get(TABLE)?
        .as_table_like()
}

/// Where the tool's metadata is, for a message: `workspace.metadata.claas-dev-lint` or
/// `package.metadata.claas-dev-lint`.
pub(crate) fn describe(section: &str) -> String {
    format!("{section}.metadata.{TABLE}")
}

/// The reason an entry gives, when it gives one that isn't empty.
pub(crate) fn read_reason(entry: &Item) -> Option<&str> {
    entry
        .as_table_like()?
        .get("reason")?
        .as_str()
        .filter(|reason| !reason.trim().is_empty())
}
