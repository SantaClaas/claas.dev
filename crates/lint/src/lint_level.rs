//! A project's Cargo lints are at least as strict as the shared ones in `shared-lints.toml`, as
//! the plan for shared Rust settings asks: Cargo can't take a workspace's lints from another
//! repository, so each project keeps them in its own `Cargo.toml` and this check compares them. A
//! shared lint may be set weaker only with a `# Weaker than the shared lints: <why>` comment above
//! its line, the way a lint exception says why in the code. Any other comment there, such as one
//! that heads a group of lints, doesn't count. A crate in a workspace has to take the workspace's lints
//! (`lints.workspace = true`), or it takes none of them.

use toml_edit::{DocumentMut, Item, TableLike};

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
            .or_else(|| item.as_table_like()?.get("level")?.as_str())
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

/// The comment that lets a project set a shared lint weaker, followed by why. Only this one counts:
/// a comment that heads a group of lints, or explains one, sits in the same place and isn't a
/// reason to weaken it.
const EXCEPTION: &str = "# Weaker than the shared lints:";

/// Whether the comments above the lint's line in the project's table include the exception with a
/// reason after it.
fn has_reason(lints: &dyn TableLike, name: &str) -> bool {
    lints
        .get_key_value(name)
        .and_then(|(key, _)| key.leaf_decor().prefix())
        .and_then(|prefix| prefix.as_str())
        .is_some_and(|prefix| {
            prefix.lines().any(|line| {
                line.trim_start()
                    .strip_prefix(EXCEPTION)
                    .is_some_and(|reason| !reason.trim().is_empty())
            })
        })
}

/// What the check says about one tool's lints in a project, such as its `clippy` table, against
/// the shared ones of that tool.
fn check_tool(
    tool: &str,
    shared: &dyn TableLike,
    own: Option<&dyn TableLike>,
    place: &str,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (name, shared_item) in shared.iter() {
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
            continue;
        }

        if own.is_some_and(|lints| has_reason(lints, name)) {
            continue;
        }

        let found = own_level.map_or_else(
            || format!("leaves out `{name}`"),
            |level| format!("sets `{name}` to {}", describe(level)),
        );
        findings.push(Finding {
            message: format!(
                "`[{place}.{tool}]` {found}, which the shared lints set to {}. Set it at least as strict, or set it weaker with a `{EXCEPTION} <why>` comment above the line.",
                describe(shared_level)
            ),
        });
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
/// shared tool.
fn check_lints(lints: Option<&dyn TableLike>, place: &str) -> Vec<Finding> {
    let Ok(shared) = SHARED.parse::<DocumentMut>() else {
        return vec![Finding {
            message: "the tool's own shared-lints.toml doesn't parse".to_owned(),
        }];
    };
    shared
        .iter()
        .filter_map(|(tool, item)| Some((tool, item.as_table_like()?)))
        .flat_map(|(tool, shared_lints)| {
            let own = lints
                .and_then(|table| table.get(tool))
                .and_then(Item::as_table_like);
            check_tool(tool, shared_lints, own, place)
        })
        .collect()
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
        .and_then(Item::as_table_like);
    let package_lints = document.get("lints").and_then(Item::as_table_like);
    let has_package = document.get("package").is_some();
    let is_workspace = document.get("workspace").is_some();

    let mut findings = Vec::new();
    if is_root && (is_workspace || !has_package) {
        findings.extend(check_lints(workspace_lints, "workspace.lints"));
    }

    if !has_package {
        return findings;
    }

    let takes_workspace = package_lints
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

    findings.extend(check_lints(package_lints, "lints"));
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
            .filter_map(|(tool, lints)| Some((tool, lints.as_table_like()?)))
            .flat_map(|(tool, lints)| {
                lints
                    .iter()
                    .filter(|(_, item)| Level::try_from(*item).is_err())
                    .map(move |(name, _)| format!("{tool}.{name}"))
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
        let text = "[workspace]\n[workspace.lints.rust]\n# Weaker than the shared lints: the browser crate needs it for its bindings.\nunsafe_code = \"allow\"\n";
        let messages = check_messages(text, true);
        assert!(
            !messages
                .iter()
                .any(|message| message.contains("`unsafe_code`"))
        );
    }

    #[test]
    fn refuses_a_weaker_lint_under_another_comment() {
        // A group's heading, or a comment that explains the lint, isn't a reason to weaken it.
        let text =
            "[workspace]\n[workspace.lints.rust]\n# Memory safety.\nunsafe_code = \"allow\"\n";
        let messages = check_messages(text, true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("`unsafe_code`"))
        );
    }

    #[test]
    fn refuses_the_exception_without_a_reason() {
        let text = "[workspace]\n[workspace.lints.rust]\n# Weaker than the shared lints:\nunsafe_code = \"allow\"\n";
        let messages = check_messages(text, true);
        assert!(
            messages
                .iter()
                .any(|message| message.contains("`unsafe_code`"))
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
