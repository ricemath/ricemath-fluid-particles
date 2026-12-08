//! The README is the crates.io page: it must start with a plain description for Rust users
//! and hold no text about the work on the repository.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    README
        .lines()
        .scan(0usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| *line == heading)
        .map(|(start, _)| start)
        .unwrap_or_else(|| panic!("README is missing the heading {heading}"))
}

#[test]
fn readme_first_line_is_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name only.
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-particles"));
}

#[test]
fn readme_first_paragraph_describes_the_crate() {
    // Given the README, when the paragraph after the title is read, then it says what the crate calculates.
    let intro = README.split("\n\n").nth(1).unwrap();
    assert!(
        !intro.starts_with('#'),
        "the introduction must come before any heading"
    );
    assert!(intro.contains("calculates"));
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations come in this order.
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install < example && example < citations);
    if README.lines().any(|line| line == "## Other languages") {
        assert!(example < position("## Other languages"));
    }
}

#[test]
fn readme_install_has_cargo_add() {
    // Given the Install section, when it is read, then it has the cargo add command.
    let install = position("## Install");
    let example = position("## Example");
    let command = README.find("cargo add ricemath-fluid-particles").unwrap();
    assert!(install < command && command < example);
}

#[test]
fn readme_has_no_text_about_the_repository_work() {
    // Given the README, when it is searched, then no factory, branch, owner or publish-state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README must not contain {text:?}");
    }
}

#[test]
fn readme_other_languages_have_status_and_link() {
    // Given Other languages, when each language header is read, then it has a status and a link to its document.
    let other = &README[position("## Other languages")..position("## Citations and licence")];
    for (heading, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let start = other
            .find(&format!("{heading}\n"))
            .unwrap_or_else(|| panic!("missing {heading}"));
        let body = &other[start + heading.len()..];
        let body = body.split_once("\n### ").map_or(body, |(first, _)| first);
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{heading} needs a status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{heading} needs a link"
        );
    }
}
