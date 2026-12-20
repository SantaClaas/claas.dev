//! Every exception in a project's typos settings says why. typos reads one settings file and can't
//! include another, and its exceptions (files left out, words allowed) are each project's own, so
//! there's nothing to share but the rule that each comes with a reason. The reason is a comment
//! above the entry or at the end of its line; one comment above a group of entries, with no blank
//! line between them, covers the group. Unlike the shared Cargo and cargo-deny settings, any
//! comment counts: an entry here is an exception by being there, and the comment is its reason.

use toml_edit::{Array, DocumentMut, Item, Table};

use super::table;

/// The lists of exceptions: files left out and patterns ignored.
const LISTS: [&str; 4] = [
    "extend-exclude",
    "extend-ignore-re",
    "extend-ignore-identifiers-re",
    "extend-ignore-words-re",
];

/// The tables of exceptions: words and identifiers allowed.
const TABLES: [&str; 2] = ["extend-words", "extend-identifiers"];

/// Something about the typos settings that the check refuses.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) message: String,
}

/// Whether some text holds a comment.
fn has_comment(text: &str) -> bool {
    text.lines().any(|line| line.trim_start().starts_with('#'))
}

/// Whether a blank line sits in some text, which ends a group of entries.
fn has_blank_line(text: &str) -> bool {
    text.split('\n')
        .skip(1)
        .collect::<Vec<_>>()
        .split_last()
        .is_some_and(|(_, middle)| middle.iter().any(|line| line.trim().is_empty()))
}

/// Whether each entry, from the text before it and the comment at the end of its line, has a
/// reason, starting from whether the list's own key has one. A comment above an entry starts a
/// group, a blank line without one ends it, and an entry with neither belongs to the group above.
fn find_reasons(starts_covered: bool, entries: &[(String, String)]) -> Vec<bool> {
    let mut is_covered = starts_covered;
    entries
        .iter()
        .map(|(above, after)| {
            if has_comment(above) {
                is_covered = true;
            } else if has_blank_line(above) {
                is_covered = false;
            }

            is_covered || has_comment(after)
        })
        .collect()
}

/// For a list, the lines above each entry and the comment at the end of its line. The text before
/// an entry starts with the rest of the line before it, which holds the previous entry's comment.
fn split_list(list: &Array) -> Vec<(String, String)> {
    let prefixes: Vec<String> = list
        .iter()
        .map(|entry| {
            entry
                .decor()
                .prefix()
                .and_then(|prefix| prefix.as_str())
                .unwrap_or_default()
                .to_owned()
        })
        .chain([list.trailing().as_str().unwrap_or_default().to_owned()])
        .collect();
    prefixes
        .windows(2)
        .map(|pair| {
            let above = pair[0]
                .split_once('\n')
                .map_or_else(String::new, |(_, rest)| format!("\n{rest}"));
            let after = pair[1]
                .split_once('\n')
                .map_or(pair[1].as_str(), |(line, _)| line)
                .to_owned();
            (above, after)
        })
        .collect()
}

/// For a table, the lines above each key and the comment at the end of its line.
fn split_table(table: &Table) -> Vec<(String, String, String)> {
    table
        .iter()
        .map(|(name, item)| {
            let above = table
                .get_key_value(name)
                .and_then(|(key, _)| key.leaf_decor().prefix())
                .and_then(|prefix| prefix.as_str())
                .unwrap_or_default();
            let after = item
                .as_value()
                .and_then(|value| value.decor().suffix())
                .and_then(|suffix| suffix.as_str())
                .unwrap_or_default();
            (name.to_owned(), format!("\n{above}"), after.to_owned())
        })
        .collect()
}

/// Whether the key that holds a list or table has a comment above it, or for a table of its own a
/// comment above its header.
fn has_key_comment(parent: &Table, name: &str) -> bool {
    let above_key = parent
        .get_key_value(name)
        .and_then(|(key, _)| key.leaf_decor().prefix())
        .and_then(|prefix| prefix.as_str())
        .is_some_and(has_comment);
    let above_header = parent
        .get(name)
        .and_then(Item::as_table)
        .and_then(|table| table.decor().prefix())
        .and_then(|prefix| prefix.as_str())
        .is_some_and(has_comment);
    above_key || above_header
}

/// Every exception without a reason in one table of the settings and the tables inside it.
fn check_table(place: &str, table: &Table, findings: &mut Vec<Finding>) {
    for (name, item) in table {
        let inner_place = if place.is_empty() {
            name.to_owned()
        } else {
            format!("{place}.{name}")
        };
        let starts_covered = has_key_comment(table, name);
        if let Some(list) = item.as_array().filter(|_| LISTS.contains(&name)) {
            let reasons = find_reasons(starts_covered, &split_list(list));
            for (entry, has_reason) in list.iter().zip(reasons) {
                if !has_reason {
                    findings.push(Finding {
                        message: format!(
                            "`{inner_place}` has {} without a comment saying why.",
                            entry.as_str().map_or_else(
                                || "an entry".to_owned(),
                                |text| format!("\"{text}\"")
                            )
                        ),
                    });
                }
            }
            continue;
        }

        let Some(inner) = table::read(item) else {
            continue;
        };
        if TABLES.contains(&name) {
            let entries = split_table(&inner);
            let texts: Vec<(String, String)> = entries
                .iter()
                .map(|(_, above, after)| (above.clone(), after.clone()))
                .collect();
            let reasons = find_reasons(starts_covered, &texts);
            for ((key, _, _), has_reason) in entries.iter().zip(reasons) {
                if !has_reason {
                    findings.push(Finding {
                        message: format!(
                            "`{inner_place}` allows `{key}` without a comment saying why."
                        ),
                    });
                }
            }
            continue;
        }

        check_table(&inner_place, &inner, findings);
    }
}

/// Checks a project's typos settings file.
pub(crate) fn check(text: &str) -> Vec<Finding> {
    let Ok(document) = text.parse::<DocumentMut>() else {
        return vec![Finding {
            message: "doesn't parse as TOML".to_owned(),
        }];
    };
    let mut findings = Vec::new();
    let root: &Table = document.as_table();
    check_table("", root, &mut findings);
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_messages(text: &str) -> Vec<String> {
        check(text)
            .into_iter()
            .map(|finding| finding.message)
            .collect()
    }

    #[test]
    fn passes_exceptions_with_reasons() {
        let text = r#"[files]
extend-exclude = [
  # Generated by pnpm.
  "pnpm-lock.yaml",
  "metrics/*.jsonl", # Written by the metrics script.
  # Lockfiles of other tools.
  "uv.lock",
  "Cargo.lock",
]

[default.extend-words]
# Project names.
Slyde = "Slyde"
Ebe = "Ebe"
"#;
        assert_eq!(check_messages(text), Vec::<String>::new());
    }

    #[test]
    fn takes_a_comment_above_the_list_or_table_for_all_of_it() {
        let text = r#"[files]
# Generated files.
extend-exclude = ["pnpm-lock.yaml", "Cargo.lock"]

# Project names.
[default.extend-words]
Slyde = "Slyde"
"#;
        assert_eq!(check_messages(text), Vec::<String>::new());
    }

    #[test]
    fn refuses_exceptions_without_reasons() {
        let text = r#"[files]
extend-exclude = ["pnpm-lock.yaml"]

[default.extend-words]
Slyde = "Slyde"
"#;
        let messages = check_messages(text);
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(messages[0].contains("`files.extend-exclude`"));
        assert!(messages[1].contains("`Slyde`"));
    }

    #[test]
    fn ends_a_group_at_a_blank_line() {
        let text = r#"[default.extend-words]
# Project names.
Slyde = "Slyde"

Ebe = "Ebe"
"#;
        let messages = check_messages(text);
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("`Ebe`"));
    }

    #[test]
    fn does_not_take_the_comment_of_the_line_before() {
        let text = r#"[files]
extend-exclude = [
  "pnpm-lock.yaml", # Generated by pnpm.
  "uv.lock",
]
"#;
        let messages = check_messages(text);
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("\"uv.lock\""));
    }
}
