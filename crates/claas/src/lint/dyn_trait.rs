//! A trait object (`dyn Trait`) only where it's needed, as [Types and dispatch] in the Rust
//! guideline asks. A generic or `impl Trait` is checked and dispatched at compile time; a trait
//! object is the tool for one value that can be one of several types at run time, such as a list of
//! different handlers, or for an interface a library gives as one. No tool can tell those cases
//! from the code, so every `dyn` says why it's there, the way `unsafe` does. Clippy has no lint for
//! it: its `disallowed-types` bans a trait in every use, in bounds too.
//!
//! [Types and dispatch]: https://github.com/SantaClaas/claas.dev/blob/main/packages/guidelines/guidelines/rust.md#types-and-dispatch

use ra_ap_syntax::{AstNode, SourceFile, ast};

use super::expectation::{self, Finding};

/// The rule's name, as an expectation names it: a trait object that's needed says why with
/// `#[cfg_attr(claas, expect(claas::dyn_trait, reason = "…"))]` on the item it's in.
pub(crate) const RULE: &str = "claas::dyn_trait";

/// Every trait object in a file.
pub(crate) fn check(file: &SourceFile, text: &str) -> Vec<Finding> {
    file.syntax()
        .descendants()
        .filter_map(ast::DynTraitType::cast)
        .filter_map(|trait_object| {
            let keyword = trait_object.dyn_token()?;
            let written = trait_object.syntax().to_string();
            Some(Finding {
                rule: RULE,
                item: trait_object.syntax().text_range(),
                span: keyword.text_range(),
                line: expectation::find_line(text, usize::from(keyword.text_range().start())),
                message: format!(
                    "`{written}` is a trait object: take a generic or `impl Trait` where one type at a \
                     time will do, or say why it needs to be one with \
                     `#[cfg_attr({}, expect({RULE}, reason = \"…\"))]` on the item it's in",
                    expectation::CONDITION
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use ra_ap_syntax::Edition;

    use super::*;

    fn check_text(text: &str) -> Vec<Finding> {
        check(&SourceFile::parse(text, Edition::Edition2024).tree(), text)
    }

    fn apply_text(text: &str) -> Vec<String> {
        let file = SourceFile::parse(text, Edition::Edition2024).tree();
        let findings = check(&file, text);
        expectation::apply(&file, text, findings, &[RULE])
            .into_iter()
            .map(|report| format!("{}: {}", report.line, report.message))
            .collect()
    }

    #[test]
    fn finds_a_trait_object_in_a_parameter() {
        let findings = check_text("fn show(value: &dyn std::fmt::Debug) {}\n");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].line.get(), 1);
        assert!(
            findings[0].message.contains("`dyn std::fmt::Debug`"),
            "{}",
            findings[0].message
        );
    }

    #[test]
    fn finds_every_trait_object() {
        let text = "struct Handlers {\n    list: Vec<Box<dyn Fn()>>,\n}\n\nfn run() -> Box<dyn std::error::Error> {\n    todo!()\n}\n";
        let lines: Vec<usize> = check_text(text)
            .iter()
            .map(|finding| finding.line.get())
            .collect();
        assert_eq!(lines, [2, 5]);
    }

    #[test]
    fn accepts_generics_and_impl_trait() {
        let text = "fn show<T: std::fmt::Debug>(value: &T) {}\nfn make() -> impl Fn() { || {} }\n";
        assert_eq!(check_text(text).len(), 0);
    }

    #[test]
    fn accepts_a_trait_object_with_a_reason() {
        let text = "#[cfg_attr(claas, expect(claas::dyn_trait, reason = \"Holds handlers of different types.\"))]\nstruct Handlers {\n    list: Vec<Box<dyn Fn()>>,\n}\n";
        assert_eq!(apply_text(text), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_trait_object_without_a_reason() {
        let text = "#[cfg_attr(claas, expect(claas::dyn_trait))]\nstruct Handlers {\n    list: Vec<Box<dyn Fn()>>,\n}\n";
        let reports = apply_text(text);
        // An expectation without a reason covers nothing, so the trait object is reported too.
        assert_eq!(reports.len(), 2, "{reports:?}");
        assert!(reports[0].contains("without saying why"), "{reports:?}");
    }

    #[test]
    fn reports_an_expectation_with_no_trait_object_left() {
        let text = "#[cfg_attr(claas, expect(claas::dyn_trait, reason = \"Was a list.\"))]\nfn show<T: std::fmt::Debug>(value: &T) {}\n";
        let reports = apply_text(text);
        assert_eq!(reports.len(), 1, "{reports:?}");
        assert!(reports[0].contains("finds nothing here"), "{reports:?}");
    }
}
