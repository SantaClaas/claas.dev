//! A project's `deny.toml` keeps the shared cargo-deny settings in `shared-deny.toml`. cargo-deny
//! reads one file and can't include another, so each project keeps its own, with its own licenses
//! and ignored advisories, and this check compares it with the shared one. A setting may be weaker,
//! and a list may hold an entry the shared list doesn't, only with a reason in the project's Cargo
//! metadata (see `exception`), laid out like the file:
//!
//! ```toml
//! [workspace.metadata.claas-dev-lint.weaker-deny.advisories]
//! yanked = { reason = "…" }
//!
//! [workspace.metadata.claas-dev-lint.weaker-deny.licenses.allow]
//! "MPL-2.0" = { reason = "…" }
//! ```
//!
//! A reason for something that isn't weaker fails too. An ignored advisory needs a reason in
//! cargo-deny's own `{ id, reason }` form, which cargo-deny shows itself.

use toml_edit::{Array, DocumentMut, Item, Table, Value};

use crate::{exception, table};

/// The shared settings, built into the tool so a project needs nothing else to run the check.
const SHARED: &str = include_str!("../shared-deny.toml");

/// Says why a project's `deny.toml` is weaker, in the layout of the file.
pub(crate) const REASONS: &str = "weaker-deny";

/// Something about a `deny.toml` that the check refuses.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) message: String,
}

/// What needs a reason: a setting, such as `advisories.yanked`, or one entry of a list, such as
/// `"MPL-2.0"` in `licenses.allow`.
#[derive(Debug, PartialEq, Eq)]
struct Weaker {
    section: String,
    key: String,
    entry: Option<String>,
}

impl Weaker {
    /// Where its reason goes, for a message.
    fn describe(&self, reasons_place: &str) -> String {
        self.entry.as_ref().map_or_else(
            || {
                format!(
                    "`[{reasons_place}.{}]`: `{} = {{ reason = \"…\" }}`",
                    self.section, self.key
                )
            },
            |entry| {
                format!(
                    "`[{reasons_place}.{}.{}]`: `\"{entry}\" = {{ reason = \"…\" }}`",
                    self.section, self.key
                )
            },
        )
    }
}

/// A value as a message shows it. The settings compared are strings, numbers and booleans.
fn describe(value: &Value) -> String {
    match value {
        Value::String(text) => format!("\"{}\"", text.value()),
        Value::Integer(number) => number.value().to_string(),
        Value::Float(number) => number.value().to_string(),
        Value::Boolean(flag) => flag.value().to_string(),
        _ => "a list or table".to_owned(),
    }
}

/// Whether a project's value is at least as strict as the shared one: the same, or for a number
/// at least as high.
fn is_as_strict(shared: &Value, own: &Value) -> bool {
    match (shared.as_float(), own.as_float()) {
        (Some(shared), Some(own)) => own >= shared,
        _ => describe(shared) == describe(own),
    }
}

/// The entries of a project's list that the shared list doesn't have.
fn find_extra_entries(shared: &Array, own: &Array) -> Vec<String> {
    let allowed: Vec<String> = shared.iter().map(describe).collect();
    own.iter()
        .filter(|entry| !allowed.contains(&describe(entry)))
        .map(|entry| {
            entry
                .as_str()
                .map_or_else(|| describe(entry), str::to_owned)
        })
        .collect()
}

/// What in one section of the project's file, such as `[licenses]`, is weaker than the shared
/// settings, with what the project has, for the message.
fn find_weaker(section: &str, shared: &Table, own: Option<&Table>) -> Vec<(Weaker, String)> {
    let mut weaker = Vec::new();
    for (key, shared_item) in shared {
        let own_value = own
            .and_then(|table| table.get(key))
            .and_then(Item::as_value);
        if let Some(shared_list) = shared_item.as_array() {
            // A list the project leaves out allows nothing beyond cargo-deny's own default, which
            // is no license at all and crates.io only.
            let extra = own_value
                .and_then(Value::as_array)
                .map_or_default(|own_list| find_extra_entries(shared_list, own_list));
            weaker.extend(extra.into_iter().map(|entry| {
                let found =
                    format!("`{section}.{key}` has \"{entry}\", which the shared list doesn't");
                let item = Weaker {
                    section: section.to_owned(),
                    key: key.to_owned(),
                    entry: Some(entry),
                };
                (item, found)
            }));
            continue;
        }

        let Some(shared_value) = shared_item.as_value() else {
            continue;
        };
        if own_value.is_some_and(|value| is_as_strict(shared_value, value)) {
            continue;
        }

        let found = own_value.map_or_else(
            || format!("`{section}.{key}` is left out"),
            |value| format!("`{section}.{key}` is {}", describe(value)),
        );
        let found = format!(
            "{found}, where the shared settings have {}",
            describe(shared_value)
        );
        let item = Weaker {
            section: section.to_owned(),
            key: key.to_owned(),
            entry: None,
        };
        weaker.push((item, found));
    }

    weaker
}

/// Every reason the project gives, with where it is and whether it says something.
fn read_reasons(reasons: Option<&Table>) -> Vec<(Weaker, bool)> {
    let mut found = Vec::new();
    let sections = reasons
        .iter()
        .flat_map(|reasons| reasons.iter())
        .filter_map(|(section, item)| Some((section, table::read(item)?)));
    for (section, keys) in sections {
        for (key, item) in &keys {
            let Some(table) = table::read(item) else {
                continue;
            };
            // A setting's entry holds its reason; a list's holds one entry per list entry.
            if table.get("reason").is_some() {
                let item_reason = exception::read_reason(item).is_some();
                let place = Weaker {
                    section: section.to_owned(),
                    key: key.to_owned(),
                    entry: None,
                };
                found.push((place, item_reason));
                continue;
            }

            for (entry, reason) in &table {
                let place = Weaker {
                    section: section.to_owned(),
                    key: key.to_owned(),
                    entry: Some(entry.to_owned()),
                };
                found.push((place, exception::read_reason(reason).is_some()));
            }
        }
    }

    found
}

/// The ignored advisories that don't say why, in cargo-deny's `{ id, reason }` form.
fn check_ignored(advisories: Option<&Table>) -> Vec<Finding> {
    let Some(ignored) = advisories
        .and_then(|table| table.get("ignore"))
        .and_then(Item::as_array)
    else {
        return Vec::new();
    };
    ignored
        .iter()
        .filter(|entry| {
            entry
                .as_inline_table()
                .and_then(|entry| entry.get("reason"))
                .and_then(Value::as_str)
                .is_none_or(|reason| reason.trim().is_empty())
        })
        .map(|entry| Finding {
            message: format!(
                "`advisories.ignore` has {} without a reason. Write it as `{{ id = \"…\", reason = \"…\" }}`.",
                describe(entry)
            ),
        })
        .collect()
}

/// Checks a project's `deny.toml` against the shared settings. `reasons` is the project's
/// `weaker-deny` table from its Cargo metadata, and `reasons_place` where that is.
pub(crate) fn check(text: &str, reasons: Option<&Table>, reasons_place: &str) -> Vec<Finding> {
    let Ok(document) = text.parse::<DocumentMut>() else {
        return vec![Finding {
            message: "doesn't parse as TOML".to_owned(),
        }];
    };
    let Ok(shared) = SHARED.parse::<DocumentMut>() else {
        return vec![Finding {
            message: "the tool's own shared-deny.toml doesn't parse".to_owned(),
        }];
    };
    let weaker: Vec<(Weaker, String)> = shared
        .iter()
        .filter_map(|(section, item)| Some((section, table::read(item)?)))
        .flat_map(|(section, shared_section)| {
            let own = document.get(section).and_then(table::read);
            find_weaker(section, &shared_section, own.as_ref())
        })
        .collect();
    let given = read_reasons(reasons);
    let mut findings = Vec::new();
    for (item, found) in &weaker {
        let reason = given.iter().find(|(place, _)| place == item);
        if reason.is_some_and(|(_, has_reason)| *has_reason) {
            continue;
        }

        let fix = if reason.is_some() {
            "give its reason one that says something in"
        } else {
            "say why in"
        };
        findings.push(Finding {
            message: format!(
                "{found}. Match the shared settings, or {fix} {}.",
                item.describe(reasons_place)
            ),
        });
    }

    for (place, _) in &given {
        if weaker.iter().any(|(item, _)| item == place) {
            continue;
        }

        findings.push(Finding {
            message: format!(
                "{} gives a reason for something that isn't weaker than the shared settings. Take the reason out.",
                place.describe(reasons_place)
            ),
        });
    }

    findings.extend(check_ignored(
        document.get("advisories").and_then(table::read).as_ref(),
    ));
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    const REASONS_PLACE: &str = "workspace.metadata.claas-dev-lint.weaker-deny";

    fn check_messages(text: &str, reasons: &str) -> Vec<String> {
        let reasons: DocumentMut = reasons.parse().expect("the reasons are TOML");
        check(text, Some(reasons.as_table()), REASONS_PLACE)
            .into_iter()
            .map(|finding| finding.message)
            .collect()
    }

    #[test]
    fn passes_the_shared_settings_themselves() {
        assert_eq!(check_messages(SHARED, ""), Vec::<String>::new());
    }

    #[test]
    fn passes_a_shorter_list_and_a_higher_threshold() {
        let text = SHARED.replace("  \"Zlib\",\n", "").replace("0.93", "0.95");
        assert_eq!(check_messages(&text, ""), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_weaker_setting() {
        let text = SHARED.replace("yanked = \"deny\"", "yanked = \"warn\"");
        let messages = check_messages(&text, "");
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("`advisories.yanked` is \"warn\""));
    }

    #[test]
    fn refuses_a_setting_left_out_and_a_lower_threshold() {
        let text = SHARED
            .replace("wildcards = \"deny\"\n", "")
            .replace("0.93", "0.8");
        let messages = check_messages(&text, "");
        assert_eq!(messages.len(), 2, "{messages:?}");
    }

    #[test]
    fn accepts_a_weaker_setting_with_a_reason() {
        let text = SHARED.replace("yanked = \"deny\"", "yanked = \"warn\"");
        let reasons =
            "[advisories]\nyanked = { reason = \"A yanked crate has no replacement yet.\" }\n";
        assert_eq!(check_messages(&text, reasons), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_weaker_setting_with_only_a_comment() {
        let text = SHARED.replace(
            "yanked = \"deny\"",
            "# A yanked crate has no replacement yet.\nyanked = \"warn\"",
        );
        assert_eq!(check_messages(&text, "").len(), 1);
    }

    #[test]
    fn refuses_an_empty_reason() {
        let text = SHARED.replace("yanked = \"deny\"", "yanked = \"warn\"");
        let messages = check_messages(&text, "[advisories]\nyanked = { reason = \"\" }\n");
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("one that says something"));
    }

    #[test]
    fn refuses_a_license_the_shared_list_does_not_have() {
        let text = SHARED.replace("  \"Zlib\",\n", "  \"Zlib\",\n  \"MPL-2.0\",\n");
        let messages = check_messages(&text, "");
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("\"MPL-2.0\""));
    }

    #[test]
    fn accepts_a_license_with_a_reason() {
        let text = SHARED.replace("  \"Zlib\",\n", "  \"Zlib\",\n  \"MPL-2.0\",\n");
        let reasons = "[licenses.allow]\n\"MPL-2.0\" = { reason = \"webpki-roots is MPL-2.0; read on 2026-12-20.\" }\n";
        assert_eq!(check_messages(&text, reasons), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_reason_nothing_needs() {
        let reasons = "[advisories]\nyanked = { reason = \"old\" }\n\n[licenses.allow]\n\"MPL-2.0\" = { reason = \"old\" }\n";
        let messages = check_messages(SHARED, reasons);
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(
            messages
                .iter()
                .all(|message| message.contains("Take the reason out"))
        );
    }

    #[test]
    fn refuses_an_ignored_advisory_without_a_reason() {
        let text = SHARED.replace(
            "unused-ignored-advisory = \"deny\"",
            "unused-ignored-advisory = \"deny\"\nignore = [\"RUSTSEC-2026-0001\", { id = \"RUSTSEC-2026-0002\", reason = \"\" }, { id = \"RUSTSEC-2026-0003\", reason = \"not reachable from our code\" }]",
        );
        let messages = check_messages(&text, "");
        assert_eq!(messages.len(), 2, "{messages:?}");
    }
}
