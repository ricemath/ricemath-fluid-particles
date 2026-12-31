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
        .find_map(|(start, line)| (line == heading).then_some(start))
        .unwrap_or_else(|| panic!("README is missing the heading {heading}"))
}

#[test]
fn readme_first_line_is_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name only.
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-particles"));
}

#[test]
fn readme_first_paragraph_describes_the_crate() {
    // Given the README, when its start is read, then the Languages line and the plain description come before Install.
    let languages = README.find("**Languages:**").unwrap();
    let install = position("## Install");
    let intro = README.split("\n\n").nth(2).unwrap();
    assert!(
        !intro.starts_with('#'),
        "the introduction must come before any heading"
    );
    assert!(intro.contains("calculates"));
    assert!(languages < install && README.find(intro).unwrap() < install);
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when the headings are found, then the sections come in the required order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = position(heading);
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    assert!(!README.lines().any(|line| line == "## Other languages"));
}

#[test]
fn readme_install_has_cargo_add() {
    // Given the Install section, when it is read, then it has the cargo add command.
    let install = position("## Install");
    let quick = position("## Quick start");
    let command = README.find("cargo add ricemath-fluid-particles").unwrap();
    assert!(install < command && command < quick);
}

#[test]
fn readme_has_a_section_for_each_function() {
    // Given the crate root, when each public function is searched, then it has a section with all its parts.
    let lib = include_str!("../src/lib.rs");
    // Generated forms follow the README section of their plain function.
    let generated: String =
        std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated"))
            .unwrap()
            .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect();
    let generated_names: Vec<_> = generated
        .lines()
        .filter_map(|line| {
            line.strip_prefix("pub fn ")?
                .split_once('(')
                .map(|(name, _)| name)
        })
        .collect();
    let mut names = Vec::new();
    for statement in lib.split("pub use ").skip(1) {
        let statement = statement.split(';').next().unwrap();
        let items = statement.split_once("::").unwrap().1;
        for item in items.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            if item.starts_with(|c: char| c.is_ascii_lowercase())
                && !generated_names.contains(&item)
            {
                names.push(item);
            }
        }
    }
    assert!(names.len() >= 36, "found {} functions", names.len());
    for name in names {
        let heading = format!("### `{name}`\n");
        let start = README
            .find(&heading)
            .unwrap_or_else(|| panic!("no section for {name}"));
        let body = &README[start..];
        let body = body[heading.len()..].split("\n### ").next().unwrap();
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(body.contains(part), "{name} lacks {part}");
        }
    }
}

#[test]
fn readme_has_release_notes_footer_and_no_progress_table() {
    // Given the README, when it is searched, then it has dated release notes, the footer and no banned text.
    assert!(README.contains("### 0.1.2 (2026-12-14)"));
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    for text in ["not yet published", "factory-progress", "| Status |"] {
        assert!(!README.contains(text), "README must not contain {text:?}");
    }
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
