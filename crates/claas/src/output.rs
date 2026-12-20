//! How the command line shows findings: drawn with their code the way rustc and Cargo draw
//! theirs, for a person, or as GitHub workflow commands, so GitHub shows each one on the pull
//! request's changes.

use std::{fmt::Write, path::Path};

use annotate_snippets::{AnnotationKind, Group, Level, Origin, Renderer, Snippet};
use claas::lint::{Files, Finding};

/// A finding, drawn: the message and its rule, then the file and the code with a marker under
/// the spot, when the finding has a place in a file `files` holds.
fn draw_one(finding: &Finding, files: &Files, renderer: &Renderer) -> String {
    let mut title = Level::ERROR.primary_title(finding.message.as_str());
    if let Some(rule) = finding.rule {
        title = title.id(rule);
    }
    let Some(path) = &finding.path else {
        return renderer.render(&[Group::with_title(title)]);
    };
    let shown_path = path.display().to_string();
    let code = finding
        .span
        .clone()
        .zip(files.get(path))
        .filter(|(span, text)| text.get(span.clone()).is_some());
    let Some((span, text)) = code else {
        return renderer.render(&[title.element(Origin::path(shown_path))]);
    };

    renderer.render(&[title.element(
        Snippet::source(text.as_str())
            .path(shown_path)
            .annotation(AnnotationKind::Primary.span(span)),
    )])
}

/// Every finding, drawn for a person, with a blank line after each, as rustc writes them.
pub(crate) fn draw(findings: &[Finding], files: &Files, renderer: &Renderer) -> String {
    findings.iter().fold(String::new(), |mut drawn, finding| {
        // Writing to a `String` can't fail.
        let _ = write!(drawn, "{}\n\n", draw_one(finding, files, renderer));
        drawn
    })
}

/// A value in a workflow command's message, with the characters GitHub reads specially escaped,
/// as its toolkit does.
fn escape_data(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

/// A value in a workflow command's properties, which also can't hold `:` or `,`.
fn escape_property(text: &str) -> String {
    escape_data(text).replace(':', "%3A").replace(',', "%2C")
}

/// The properties that place a finding: its file, line and column, and its rule as the title.
fn write_properties(finding: &Finding) -> String {
    let path = finding.path.as_deref().map(Path::to_string_lossy);
    let places = [
        path.map(|path| format!("file={}", escape_property(&path.replace('\\', "/")))),
        finding.line.map(|line| format!("line={line}")),
        finding.column.map(|column| format!("col={column}")),
        finding
            .rule
            .map(|rule| format!("title={}", escape_property(rule))),
    ];
    places.into_iter().flatten().collect::<Vec<_>>().join(",")
}

/// Every finding as a GitHub `::error` workflow command, one line each.
pub(crate) fn annotate(findings: &[Finding]) -> String {
    findings
        .iter()
        .fold(String::new(), |mut commands, finding| {
            let properties = write_properties(finding);
            let separator = if properties.is_empty() { "" } else { " " };
            // Writing to a `String` can't fail.
            let _ = writeln!(
                commands,
                "::error{separator}{properties}::{}",
                escape_data(&finding.message)
            );
            commands
        })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use claas::lint;

    use super::*;

    const TEXT: &str = "struct Handlers {\n    list: Vec<Box<dyn Fn()>>,\n}\n";

    fn check() -> (Files, Vec<Finding>) {
        let files = Files::from([(PathBuf::from("src/handlers.rs"), TEXT.to_owned())]);
        let findings = lint::check_files(&files);
        (files, findings)
    }

    #[test]
    fn draws_the_code_with_a_marker_under_the_spot() {
        let (files, findings) = check();
        let drawn = draw(&findings, &files, &Renderer::plain());
        assert!(
            drawn.starts_with("error[claas::dyn_trait]: `dyn Fn()` is a trait object"),
            "{drawn}"
        );
        assert!(drawn.contains("--> src/handlers.rs:2:19"), "{drawn}");
        assert!(drawn.contains("list: Vec<Box<dyn Fn()>>,"), "{drawn}");
        assert!(drawn.contains("^^^"), "{drawn}");
    }

    #[test]
    fn draws_a_missing_file_by_its_message() {
        let files = Files::from([(
            PathBuf::from("Cargo.toml"),
            "[package]\nname = \"tool\"\n".to_owned(),
        )]);
        let findings = lint::check_files(&files);
        let drawn = draw(&findings, &files, &Renderer::plain());
        assert!(drawn.contains("error: deny.toml is missing"), "{drawn}");
    }

    #[test]
    fn annotates_a_finding_with_its_place_and_rule() {
        let (_, findings) = check();
        let annotations = annotate(&findings);
        assert!(
            annotations.starts_with(
                "::error file=src/handlers.rs,line=2,col=19,title=claas%3A%3Adyn_trait::`dyn Fn()` is a trait object"
            ),
            "{annotations}"
        );
        assert_eq!(annotations.lines().count(), 1);
    }

    #[test]
    fn escapes_what_github_reads_specially() {
        assert_eq!(escape_data("100%\nsure"), "100%25%0Asure");
        assert_eq!(escape_property("a:b,c"), "a%3Ab%2Cc");
    }
}
