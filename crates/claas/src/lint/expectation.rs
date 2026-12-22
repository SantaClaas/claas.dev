//! Exceptions to the tool's own rules in Rust code, written like rustc's `#[expect]` so they read
//! the same as a Clippy exception and say why:
//!
//! ```rust,ignore
//! #[cfg_attr(claas, expect(claas::conversion, reason = "A constant calls it."))]
//! const fn read(number: i64) -> Option<Self> { … }
//! ```
//!
//! Stable Rust can't name a lint of another tool in `#[expect]` (`#![register_tool]` is unstable,
//! rust-lang/rust#66079), so the attribute sits inside a `cfg_attr` whose condition is never set:
//! rustc drops it before it resolves anything, it costs nothing in the build, and this tool reads
//! it from the syntax tree. The condition is known to rustc through `check-cfg` in the shared
//! lints. Once the tool can register its name, the `cfg_attr` around it goes, and the `expect`
//! inside stays as it is.
//!
//! As with rustc's, an expectation that nothing fulfils fails, so none outlives its need, and it
//! covers the item it's on with everything inside it.

use std::num::NonZeroUsize;

use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, SyntaxKind, TextRange, ast};

use super::{Rule, reason::Reason};

/// The `cfg` condition the expectations sit behind, which nothing sets.
pub(crate) const CONDITION: &str = "claas";

/// What one of the tool's rules found in a Rust file.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    /// The rule that found it.
    pub(crate) rule: Rule,
    /// The item the finding is about, which an expectation on it or around it covers.
    pub(crate) item: TextRange,
    /// The code the finding points at, such as a keyword, which a report marks.
    pub(crate) span: TextRange,
    /// From 1, as editors count.
    pub(crate) line: NonZeroUsize,
    pub(crate) message: String,
}

/// What the tool reports about a file, after the expectations answered what they cover.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Report {
    /// The rule that found it, [`Rule::Expectation`] for a problem with an expectation itself.
    pub(crate) rule: Rule,
    /// The code to mark.
    pub(crate) span: TextRange,
    /// From 1, as editors count.
    pub(crate) line: NonZeroUsize,
    pub(crate) message: String,
}

/// One `expect` the code holds.
#[derive(Debug, PartialEq, Eq)]
struct Expectation {
    /// The rule as the attribute writes it, for a message.
    written: String,
    /// The rule it names, unless it names none of the tool's rules on Rust code.
    rule: Option<Rule>,
    reason: Option<Reason>,
    /// The item the attribute is on.
    item: TextRange,
    /// The attribute itself.
    span: TextRange,
    line: NonZeroUsize,
}

/// The line, from 1, that an offset in the text is on.
pub(crate) fn find_line(text: &str, offset: usize) -> NonZeroUsize {
    NonZeroUsize::MIN.saturating_add(
        text.get(..offset)
            .map_or(0, |before| before.matches('\n').count()),
    )
}

/// A string literal's text without its quotes, plain or raw.
fn unquote(literal: &str) -> &str {
    literal
        .trim_start_matches('r')
        .trim_matches('#')
        .trim_matches('"')
}

/// An attribute behind the tool's condition that isn't written as one expectation the tool can
/// read, such as `cfg_attr(claas, allow(…))` or one with an argument besides its reason.
struct Malformed;

/// Whether the attribute's condition names the tool's, alone or inside `all`, `any` or `not`.
fn names_condition(cfg_attr: &ast::CfgAttrMeta) -> bool {
    cfg_attr.cfg_predicate().is_some_and(|predicate| {
        predicate
            .syntax()
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .any(|token| token.kind() == SyntaxKind::IDENT && token.text() == CONDITION)
    })
}

/// The rule and reason of the `expect(…)` inside the tool's `cfg_attr`.
fn read_expect(cfg_attr: &ast::CfgAttrMeta) -> Result<(String, Option<String>), Malformed> {
    if cfg_attr.cfg_predicate().ok_or(Malformed)?.syntax().text() != CONDITION {
        return Err(Malformed);
    }

    let mut metas = cfg_attr.metas();
    let (Some(ast::Meta::TokenTreeMeta(expect)), None) = (metas.next(), metas.next()) else {
        return Err(Malformed);
    };
    if expect.path().ok_or(Malformed)?.syntax().text() != "expect" {
        return Err(Malformed);
    }

    let tokens: Vec<(SyntaxKind, String)> = expect
        .token_tree()
        .ok_or(Malformed)?
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| (token.kind(), token.text().to_owned()))
        .collect();
    let [
        (SyntaxKind::L_PAREN, _),
        inside @ ..,
        (SyntaxKind::R_PAREN, _),
    ] = tokens.as_slice()
    else {
        return Err(Malformed);
    };
    let split = inside
        .iter()
        .position(|(syntax, _)| *syntax == SyntaxKind::COMMA)
        .unwrap_or(inside.len());
    let (path, rest) = inside.split_at(split);
    let is_path = !path.is_empty()
        && path.iter().all(|(syntax, _)| {
            matches!(
                syntax,
                SyntaxKind::IDENT | SyntaxKind::COLON | SyntaxKind::COLON2
            )
        });
    if !is_path {
        return Err(Malformed);
    }

    let rule: String = path.iter().map(|(_, text)| text.as_str()).collect();
    let reason = match rest {
        [] => None,
        [
            (SyntaxKind::COMMA, _),
            (SyntaxKind::IDENT, key),
            (SyntaxKind::EQ, _),
            (SyntaxKind::STRING, literal),
        ] if key == "reason" => Some(unquote(literal).to_owned()),
        _ => return Err(Malformed),
    };
    Ok((rule, reason))
}

/// The rule and reason of an attribute written as `cfg_attr(claas, expect(…))`, [`Malformed`]
/// for another attribute behind the tool's condition, or nothing for any other attribute.
fn read_attribute(attribute: &ast::Attr) -> Option<Result<(String, Option<String>), Malformed>> {
    let ast::Meta::CfgAttrMeta(cfg_attr) = attribute.meta()? else {
        return None;
    };
    if !names_condition(&cfg_attr) {
        return None;
    }

    Some(read_expect(&cfg_attr))
}

/// Where an attribute that's [`Malformed`] is.
struct MalformedAt {
    span: TextRange,
    line: NonZeroUsize,
}

/// Every expectation in a file, with the item it's on, and every attribute behind the tool's
/// condition that isn't one.
fn collect(file: &SourceFile, text: &str) -> (Vec<Expectation>, Vec<MalformedAt>) {
    let mut expectations = Vec::new();
    let mut malformed = Vec::new();
    for attribute in file.syntax().descendants().filter_map(ast::Attr::cast) {
        let Some(read) = read_attribute(&attribute) else {
            continue;
        };

        let span = attribute.syntax().text_range();
        let line = find_line(text, usize::from(span.start()));
        let (Ok((written, reason)), Some(parent)) = (read, attribute.syntax().parent()) else {
            malformed.push(MalformedAt { span, line });
            continue;
        };

        expectations.push(Expectation {
            rule: written
                .parse()
                .ok()
                .filter(|rule| Rule::CODE.contains(rule)),
            written,
            reason: reason
                .as_deref()
                .and_then(|reason| Reason::try_from(reason).ok()),
            item: parent.text_range(),
            span,
            line,
        });
    }
    (expectations, malformed)
}

/// What to report about a file: each finding no expectation covers, each expectation that's
/// written wrong or names no rule it knows, each that nothing fulfils, and each other attribute
/// behind the tool's condition.
pub(crate) fn apply(file: &SourceFile, text: &str, findings: Vec<Finding>) -> Vec<Report> {
    let (expectations, malformed) = collect(file, text);
    let mut fulfilled = vec![false; expectations.len()];
    let mut reports = Vec::new();
    for finding in findings {
        let covering = expectations.iter().position(|expectation| {
            expectation.rule == Some(finding.rule)
                && expectation.reason.is_some()
                && expectation.item.contains_range(finding.item)
        });
        if let Some(index) = covering {
            if let Some(is_fulfilled) = fulfilled.get_mut(index) {
                *is_fulfilled = true;
            }
            continue;
        }

        reports.push(Report {
            rule: finding.rule,
            span: finding.span,
            line: finding.line,
            message: finding.message,
        });
    }

    for (expectation, is_fulfilled) in expectations.iter().zip(fulfilled) {
        let rule = &expectation.written;
        let problem = if expectation.rule.is_none() {
            let names: Vec<&str> = Rule::CODE.iter().map(|known| known.name()).collect();
            format!(
                "expects `{rule}`, which isn't one of the tool's rules on Rust code ({})",
                names.join(", ")
            )
        } else if expectation.reason.is_none() {
            format!("expects `{rule}` without saying why: add `reason = \"…\"`")
        } else if !is_fulfilled {
            format!("expects `{rule}`, which finds nothing here any more: take the expectation out")
        } else {
            continue;
        };
        reports.push(Report {
            rule: Rule::Expectation,
            span: expectation.span,
            line: expectation.line,
            message: problem,
        });
    }

    for attribute in malformed {
        reports.push(Report {
            rule: Rule::Expectation,
            span: attribute.span,
            line: attribute.line,
            message: format!(
                "`cfg_attr({CONDITION}, …)` isn't an expectation the tool can read, so it covers nothing: write it as `#[cfg_attr({CONDITION}, expect(claas::<rule>, reason = \"…\"))]`"
            ),
        });
    }

    reports.sort_by_key(|report| report.span.start());
    reports
}

#[cfg(test)]
mod tests {
    use ra_ap_syntax::{Edition, TextSize};

    use super::*;

    /// A finding on the function that starts at `marker` in the text.
    fn find_at(text: &str, marker: &str) -> Finding {
        let file = SourceFile::parse(text, Edition::Edition2024).tree();
        let offset = text.find(marker).expect("the marker is in the text");
        let item = file
            .syntax()
            .descendants()
            .filter_map(ast::Fn::cast)
            .find(|function| {
                function
                    .syntax()
                    .text_range()
                    .contains(TextSize::try_from(offset).expect("the text is short"))
            })
            .expect("a function is at the marker")
            .syntax()
            .text_range();
        Finding {
            rule: Rule::Conversion,
            item,
            span: item,
            line: find_line(text, offset),
            message: "a finding".to_owned(),
        }
    }

    fn apply_messages(text: &str, findings: Vec<Finding>) -> Vec<String> {
        let file = SourceFile::parse(text, Edition::Edition2024).tree();
        apply(&file, text, findings)
            .into_iter()
            .map(|report| report.message)
            .collect()
    }

    #[test]
    fn answers_a_finding_on_its_item() {
        let text = "impl A {\n    #[cfg_attr(claas, expect(claas::conversion, reason = \"A constant calls it.\"))]\n    const fn read(number: i64) -> Option<Self> { None }\n}\n";
        let finding = find_at(text, "read");
        assert_eq!(apply_messages(text, vec![finding]), Vec::<String>::new());
    }

    #[test]
    fn answers_findings_inside_the_item_it_is_on() {
        let text = "#[cfg_attr(claas, expect(claas::conversion, reason = r\"Generated.\"))]\nimpl A {\n    fn read(number: i64) -> Option<Self> { None }\n    fn take(number: u8) -> Option<Self> { None }\n}\n";
        let findings = vec![find_at(text, "read"), find_at(text, "take")];
        assert_eq!(apply_messages(text, findings), Vec::<String>::new());
    }

    #[test]
    fn reports_a_finding_without_an_expectation() {
        let text = "impl A {\n    fn read(number: i64) -> Option<Self> { None }\n}\n";
        let finding = find_at(text, "read");
        assert_eq!(apply_messages(text, vec![finding]), ["a finding"]);
    }

    #[test]
    fn refuses_an_expectation_without_a_reason() {
        let text = "impl A {\n    #[cfg_attr(claas, expect(claas::conversion))]\n    fn read(number: i64) -> Option<Self> { None }\n}\n";
        let finding = find_at(text, "read");
        let messages = apply_messages(text, vec![finding]);
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(
            messages
                .iter()
                .any(|message| message.contains("without saying why"))
        );
    }

    #[test]
    fn treats_a_blank_reason_as_none() {
        let text = "impl A {\n    #[cfg_attr(claas, expect(claas::conversion, reason = \" \"))]\n    fn read(number: i64) -> Option<Self> { None }\n}\n";
        let finding = find_at(text, "read");
        let messages = apply_messages(text, vec![finding]);
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(messages.contains(&"a finding".to_owned()), "{messages:?}");
    }

    #[test]
    fn refuses_an_expectation_nothing_fulfils() {
        let text = "impl A {\n    #[cfg_attr(claas, expect(claas::conversion, reason = \"Old.\"))]\n    fn new() -> Self { Self }\n}\n";
        let messages = apply_messages(text, Vec::new());
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("finds nothing here any more"));
    }

    #[test]
    fn refuses_a_rule_it_does_not_know() {
        let text =
            "#[cfg_attr(claas, expect(claas::coercion, reason = \"Not a rule.\"))]\nfn read() {}\n";
        let messages = apply_messages(text, Vec::new());
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("isn't one of the tool's rules"));
    }

    #[test]
    fn refuses_a_rule_on_settings_files() {
        let text = "#[cfg_attr(claas, expect(claas::lint_levels, reason = \"Not on code.\"))]\nfn read() {}\n";
        let messages = apply_messages(text, Vec::new());
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("isn't one of the tool's rules on Rust code"));
    }

    #[test]
    fn refuses_attributes_behind_the_condition_that_are_no_expectation() {
        let attributes = [
            "#[cfg_attr(claas, allow(claas::conversion))]",
            "#[cfg_attr(claas, expect(claas::conversion, reason = \"Old.\"), inline)]",
            "#[cfg_attr(claas, expect(claas::conversion, reason = \"Old.\", extra = 1))]",
            "#[cfg_attr(claas, expect(reason = \"Old.\"))]",
            "#[cfg_attr(claas, expect)]",
            "#[cfg_attr(all(claas, test), expect(claas::conversion, reason = \"Old.\"))]",
            "#[cfg_attr(not(claas), expect(claas::conversion, reason = \"Old.\"))]",
        ];
        for attribute in attributes {
            let text = format!("{attribute}\nfn read() {{}}\n");
            let messages = apply_messages(&text, Vec::new());
            assert_eq!(messages.len(), 1, "{attribute}: {messages:?}");
            assert!(
                messages[0].contains("isn't an expectation the tool can read"),
                "{attribute}: {messages:?}"
            );
        }
    }

    #[test]
    fn leaves_other_conditions_alone() {
        let text = "#[cfg_attr(test, allow(dead_code))]\n#[cfg_attr(feature = \"claas-like\", inline)]\nfn read() {}\n";
        assert_eq!(apply_messages(text, Vec::new()), Vec::<String>::new());
    }

    #[test]
    fn refuses_to_expect_the_expectation_rule() {
        let text = "#[cfg_attr(claas, expect(claas::expectation, reason = \"Can't be.\"))]\nfn read() {}\n";
        let messages = apply_messages(text, Vec::new());
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("isn't one of the tool's rules on Rust code"));
    }

    #[test]
    fn reports_a_problem_with_an_expectation_under_its_rule() {
        let text =
            "#[cfg_attr(claas, expect(claas::conversion, reason = \"Old.\"))]\nfn read() {}\n";
        let file = SourceFile::parse(text, Edition::Edition2024).tree();
        let rules: Vec<Rule> = apply(&file, text, Vec::new())
            .into_iter()
            .map(|report| report.rule)
            .collect();
        assert_eq!(rules, [Rule::Expectation]);
    }

    /// Fails once the pinned toolchain lets a crate register a tool's name, so the expectations
    /// move to plain `#[expect(claas::…)]` then (see the module's documentation).
    #[test]
    fn register_tool_is_still_unstable() {
        let folder = std::env::temp_dir().join(format!("register-tool-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("the temporary folder can be made");
        let source = folder.join("lib.rs");
        std::fs::write(&source, "#![register_tool(claas)]\n").expect("the source can be written");
        let output = std::process::Command::new("rustc")
            .args([
                "--edition",
                "2024",
                "--crate-type",
                "lib",
                "--emit",
                "metadata",
                "-o",
            ])
            .arg(folder.join("out"))
            .arg(&source)
            .output()
            .expect("rustc runs");
        std::fs::remove_dir_all(&folder).expect("the temporary folder can be removed");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(
            message.contains("E0658"),
            "`#![register_tool]` is stable now: switch the expectations from \
             `#[cfg_attr(claas, expect(…))]` to `#[expect(…)]` with the tool registered, \
             and update record 0007. rustc said: {message}"
        );
    }

    #[test]
    fn leaves_other_attributes_alone() {
        let text = "#[cfg_attr(test, expect(dead_code, reason = \"Only tests use it.\"))]\n#[must_use]\nfn read() {}\n";
        assert_eq!(apply_messages(text, Vec::new()), Vec::<String>::new());
    }
}
