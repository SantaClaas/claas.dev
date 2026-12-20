//! A project's Cargo lints are at least as strict as the shared ones in `shared-lints.toml`, as
//! the plan for shared Rust settings asks: Cargo can't take a workspace's lints from another
//! repository, so each project keeps them in its own `Cargo.toml` and this check compares them. A
//! shared lint may be set weaker only with a reason in the tool's metadata (see `exception`), the
//! way a lint exception says why in the code:
//!
//! ```toml
//! [workspace.metadata.claas-dev-lint.weaker-lints.rust]
//! unsafe_code = { reason = "The browser crate needs it for its bindings." }
//! ```
//!
//! A reason for a lint that isn't weaker fails too, so none outlives its need. A crate in a
//! workspace has to take the workspace's lints (`lints.workspace = true`), or it takes none of
//! them.

use toml_edit::{DocumentMut, Item, Table};

use crate::{exception, table};

/// The shared levels, built into the tool so a project needs nothing else to run the check.
const SHARED: &str = include_str!("../shared-lints.toml");

/// How strict a lint is set, from the weakest. Cargo writes it as a string or as `level` in a
/// table with a `priority`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Allow,
    Warn,
    Deny,
    Forbid,
}

impl TryFrom<&Item> for Level {
    type Error = ();

    fn try_from(item: &Item) -> Result<Self, Self::Error> {
        let written = item
            .as_str()
            .or_else(|| item.get("level")?.as_str())
            .ok_or(())?;
        match written {
            "allow" => Ok(Self::Allow),
            "warn" => Ok(Self::Warn),
            "deny" => Ok(Self::Deny),
            "forbid" => Ok(Self::Forbid),
            _ => Err(()),
        }
    }
}

/// Something about a `Cargo.toml`'s lints that the check refuses.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) message: String,
}

/// Says why a project sets each shared lint weaker: one table per tool, as in `[lints]`, with a
/// `{ reason = "…" }` per lint.
const REASONS: &str = "weaker-lints";

/// The entries of a lint's list setting, such as `check-cfg`, as written.
fn read_list(item: Option<&Item>, setting: &str) -> Vec<String> {
    item.and_then(|item| item.get(setting))
        .and_then(Item::as_array)
        .map_or_else(Vec::new, |list| {
            list.iter()
                .filter_map(|entry| entry.as_str().map(str::to_owned))
                .collect()
        })
}

/// What the check says about a shared lint's `check-cfg`: a project's has every shared entry, so
/// rustc knows the conditions the shared tools rely on, and may add its own.
fn check_configuration(
    tool: &str,
    name: &str,
    shared: &Item,
    own: Option<&Table>,
    place: &str,
) -> Vec<Finding> {
    let own_entries = read_list(own.and_then(|lints| lints.get(name)), "check-cfg");
    read_list(Some(shared), "check-cfg")
        .into_iter()
        .filter(|entry| !own_entries.contains(entry))
        .map(|entry| Finding {
            message: format!(
                "`[{place}.{tool}]` `{name}` leaves out the shared `check-cfg` entry `{entry}`: write it as a table with `check-cfg = [\"{entry}\"]`."
            ),
        })
        .collect()
}

/// What the check says about one tool's lints in a project, such as its `clippy` table, against
/// the shared ones of that tool. `reasons` is the tool's table of reasons for weaker lints.
fn check_tool(
    tool: &str,
    shared: &Table,
    own: Option<&Table>,
    place: &str,
    reasons: Option<&Table>,
    reasons_place: &str,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut weaker = Vec::new();
    for (name, shared_item) in shared {
        let Ok(shared_level) = Level::try_from(shared_item) else {
            continue;
        };
        if shared_level == Level::Allow {
            continue;
        }

        let own_level = own
            .and_then(|lints| lints.get(name))
            .and_then(|item| Level::try_from(item).ok());
        if own_level.is_some_and(|level| level >= shared_level) {
            findings.extend(check_configuration(tool, name, shared_item, own, place));
            continue;
        }

        weaker.push(name);
        if reasons.and_then(|reasons| reasons.get(name)).is_some() {
            continue;
        }

        let found = own_level.map_or_else(
            || format!("leaves out `{name}`"),
            |level| format!("sets `{name}` to {}", describe(level)),
        );
        findings.push(Finding {
            message: format!(
                "`[{place}.{tool}]` {found}, which the shared lints set to {}. Set it at least as strict, or say why it's weaker in `[{reasons_place}.{tool}]`: `{name} = {{ reason = \"…\" }}`.",
                describe(shared_level)
            ),
        });
    }

    for (name, entry) in reasons.iter().flat_map(|reasons| reasons.iter()) {
        if !weaker.contains(&name) {
            findings.push(Finding {
                message: format!(
                    "`[{reasons_place}.{tool}]` has a reason for `{name}`, which isn't set weaker than a shared lint. Take the reason out."
                ),
            });
            continue;
        }

        if exception::read_reason(entry).is_none() {
            findings.push(Finding {
                message: format!(
                    "`[{reasons_place}.{tool}]` sets `{name}` without a reason. Write it as `{name} = {{ reason = \"…\" }}`."
                ),
            });
        }
    }

    findings
}

/// A level as Cargo writes it.
const fn describe(level: Level) -> &'static str {
    match level {
        Level::Allow => "\"allow\"",
        Level::Warn => "\"warn\"",
        Level::Deny => "\"deny\"",
        Level::Forbid => "\"forbid\"",
    }
}

/// What the check says about one lints table, a workspace's or a package's own, against every
/// shared tool. `section` is where the table and its reasons are: `workspace` or `package`.
fn check_lints(
    lints: Option<&Table>,
    place: &str,
    document: &DocumentMut,
    section: &str,
) -> Vec<Finding> {
    let Ok(shared) = SHARED.parse::<DocumentMut>() else {
        return vec![Finding {
            message: "the tool's own shared-lints.toml doesn't parse".to_owned(),
        }];
    };
    let reasons = exception::find(document, section)
        .and_then(|metadata| metadata.get(REASONS).and_then(table::read));
    let reasons_place = format!("{}.{REASONS}", exception::describe(section));
    let mut findings: Vec<Finding> = shared
        .iter()
        .filter_map(|(tool, item)| Some((tool, table::read(item)?)))
        .flat_map(|(tool, shared_lints)| {
            let own = lints
                .and_then(|lints| lints.get(tool))
                .and_then(table::read);
            let tool_reasons = reasons
                .as_ref()
                .and_then(|reasons| reasons.get(tool))
                .and_then(table::read);
            check_tool(
                tool,
                &shared_lints,
                own.as_ref(),
                place,
                tool_reasons.as_ref(),
                &reasons_place,
            )
        })
        .collect();
    let unknown_tools = reasons
        .iter()
        .flat_map(|reasons| reasons.iter())
        .filter(|(tool, _)| shared.get(tool).is_none())
        .map(|(tool, _)| Finding {
            message: format!(
                "`[{reasons_place}]` has reasons for `{tool}`, which has no shared lints. Take them out."
            ),
        });
    findings.extend(unknown_tools);
    findings
}

/// Checks one `Cargo.toml`. `is_root` says whether it is the repository's own, at its top: a
/// workspace there holds the lints for every crate in it, and a crate below takes them with
/// `lints.workspace = true`.
pub(crate) fn check(text: &str, is_root: bool) -> Vec<Finding> {
    let Ok(document) = text.parse::<DocumentMut>() else {
        return vec![Finding {
            message: "doesn't parse as TOML".to_owned(),
        }];
    };
    let workspace_lints = document
        .get("workspace")
        .and_then(|workspace| workspace.get("lints"))
        .and_then(table::read);
    let package_lints = document.get("lints").and_then(table::read);
    let has_package = document.get("package").is_some();
    let is_workspace = document.get("workspace").is_some();

    let mut findings = Vec::new();
    if is_root && (is_workspace || !has_package) {
        findings.extend(check_lints(
            workspace_lints.as_ref(),
            "workspace.lints",
            &document,
            "workspace",
        ));
    }

    if !has_package {
        return findings;
    }

    let takes_workspace = package_lints
        .as_ref()
        .and_then(|lints| lints.get("workspace"))
        .and_then(Item::as_bool)
        == Some(true);
    if takes_workspace {
        return findings;
    }

    // A crate on its own at the top has no workspace to take lints from, so it's checked by its
    // own below; any other crate takes the workspace's.
    let is_single_crate = is_root && !is_workspace;
    if package_lints.is_none() && !is_single_crate {
        findings.push(Finding {
            message: "takes no lints: add `[lints]` with `workspace = true`, so the crate gets the workspace's.".to_owned(),
        });
        return findings;
    }

    findings.extend(check_lints(
        package_lints.as_ref(),
        "lints",
        &document,
        "package",
    ));
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_messages(text: &str, is_root: bool) -> Vec<String> {
        check(text, is_root)
            .into_iter()
            .map(|finding| finding.message)
            .collect()
    }

    #[test]
    fn reads_every_shared_level() {
        let shared: DocumentMut = SHARED.parse().expect("the shared lints are TOML");
        let unreadable: Vec<String> = shared
            .iter()
            .filter_map(|(tool, lints)| Some((tool, table::read(lints)?)))
            .flat_map(|(tool, lints)| {
                lints
                    .iter()
                    .filter(|(_, item)| Level::try_from(*item).is_err())
                    .map(|(name, _)| format!("{tool}.{name}"))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            unreadable.is_empty(),
            "levels the check would skip: {unreadable:?}"
        );
    }

    #[test]
    fn passes_the_shared_lints_themselves() {
        let text = SHARED
            .replace("[rust]", "[workspace.lints.rust]")
            .replace("[cargo]", "[workspace.lints.cargo]")
            .replace("[clippy]", "[workspace.lints.clippy]");
        assert_eq!(
            check_messages(&format!("[workspace]\n{text}"), true),
            Vec::<String>::new()
        );
    }

    #[test]
    fn finds_a_lint_left_out() {
        let messages = check_messages("[workspace]\n[workspace.lints.rust]\n", true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("leaves out `unsafe_code`"))
        );
    }

    #[test]
    fn finds_a_lint_set_weaker() {
        let text = "[workspace]\n[workspace.lints.rust]\nunsafe_code = \"warn\"\n";
        let messages = check_messages(text, true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("sets `unsafe_code` to \"warn\""))
        );
    }

    #[test]
    fn accepts_a_weaker_lint_with_a_reason() {
        let text = "[workspace]\n[workspace.lints.rust]\nunsafe_code = \"allow\"\n\n[workspace.metadata.claas-dev-lint.weaker-lints.rust]\nunsafe_code = { reason = \"The browser crate needs it for its bindings.\" }\n";
        let messages = check_messages(text, true);
        assert!(
            !messages
                .iter()
                .any(|message| message.contains("`unsafe_code`")),
            "{messages:?}"
        );
    }

    #[test]
    fn refuses_a_weaker_lint_with_only_a_comment() {
        let text = "[workspace]\n[workspace.lints.rust]\n# The browser crate needs it.\nunsafe_code = \"allow\"\n";
        let messages = check_messages(text, true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("sets `unsafe_code` to \"allow\""))
        );
    }

    #[test]
    fn refuses_an_empty_reason() {
        let text = "[workspace]\n[workspace.lints.rust]\nunsafe_code = \"allow\"\n\n[workspace.metadata.claas-dev-lint.weaker-lints.rust]\nunsafe_code = { reason = \" \" }\n";
        let messages = check_messages(text, true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("sets `unsafe_code` without a reason"))
        );
    }

    #[test]
    fn refuses_a_reason_no_lint_needs() {
        let text = "[workspace]\n[workspace.lints.rust]\n\n[workspace.metadata.claas-dev-lint.weaker-lints]\nrust = { unknown_lint = { reason = \"old\" } }\nrustdoc = { broken_intra_doc_links = { reason = \"old\" } }\n";
        let messages = check_messages(text, true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("reason for `unknown_lint`"))
        );
        assert!(
            messages
                .iter()
                .any(|message| message.contains("reasons for `rustdoc`"))
        );
    }

    #[test]
    fn reads_a_single_crates_reasons_from_its_package() {
        let text = "[package]\nname = \"tool\"\n\n[lints.rust]\nunsafe_code = \"allow\"\n\n[package.metadata.claas-dev-lint.weaker-lints.rust]\nunsafe_code = { reason = \"It wraps a C library.\" }\n";
        let messages = check_messages(text, true);
        assert!(
            !messages
                .iter()
                .any(|message| message.contains("`unsafe_code`")),
            "{messages:?}"
        );
    }

    #[test]
    fn accepts_a_stricter_lint_and_the_table_form() {
        let text = "[workspace]\n[workspace.lints.clippy]\npedantic = { level = \"deny\", priority = -1 }\n";
        let messages = check_messages(text, true);
        assert!(
            !messages
                .iter()
                .any(|message| message.contains("`pedantic`"))
        );
    }

    #[test]
    fn finds_a_check_cfg_entry_left_out() {
        let text = "[workspace]\n[workspace.lints.rust]\nunexpected_cfgs = \"warn\"\n";
        let messages = check_messages(text, true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("`check-cfg` entry `cfg(claas_dev_lint)`")),
            "{messages:?}"
        );
    }

    #[test]
    fn finds_a_crate_without_lints() {
        let text = "[package]\nname = \"server\"\n";
        assert_eq!(check(text, false).len(), 1);
    }

    #[test]
    fn accepts_a_crate_that_takes_the_workspace_lints() {
        let text = "[package]\nname = \"server\"\n\n[lints]\nworkspace = true\n";
        assert_eq!(check_messages(text, false), Vec::<String>::new());
    }

    #[test]
    fn checks_a_single_crate_at_the_root_by_its_own_lints() {
        let messages = check_messages("[package]\nname = \"tool\"\n", true);
        assert!(
            messages
                .iter()
                .any(|message| message.starts_with("`[lints.rust]`"))
        );
    }
}
