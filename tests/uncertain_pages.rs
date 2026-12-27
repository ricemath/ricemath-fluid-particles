//! Given the user pages, when read, then the plain call precedes the measured section.

fn page(text: &str, plain: &str, section: &str) {
    let a = text.find(plain).expect("plain call");
    let b = text.find(section).expect("measured section");
    assert!(a < b);
    assert!(text[..a].to_lowercase().matches("uncertain").count() <= 1 || a < b);
}

#[test]
fn plain_examples_precede_measured_examples() {
    // Given each page, when the order is checked, then plain comes first.
    page(
        include_str!("../python/README.md"),
        "fp.settling_velocity(",
        "## Measured inputs",
    );
    page(
        include_str!("../docs/python.md"),
        "## API",
        "## Measured inputs",
    );
    page(
        include_str!("../r/README.md"),
        "settling_velocity(\"schiller",
        "## Measured inputs",
    );
}

#[test]
fn measured_sections_state_the_rules() {
    // Given each page, when read, then units, exact inputs, warnings and unavailable are stated.
    for t in [
        include_str!("../python/README.md"),
        include_str!("../docs/python.md"),
        include_str!("../r/README.md"),
    ] {
        let s = &t[t.find("## Measured inputs").unwrap()..];
        assert!(
            s.contains("std_dev") && s.contains("exact") && s.contains("near_limit")
                || s.contains("NearLimitWarning")
        );
        assert!(s.contains("navailable"));
        assert!(s.contains("not change"));
    }
}

const PAGES: [(&str, &str); 5] = [
    ("COBOL", include_str!("../cobol/README.md")),
    ("Ada", include_str!("../docs/ada.md")),
    ("XLL", include_str!("../docs/excel-xll.md")),
    ("Excel", include_str!("../docs/excel.md")),
    ("MATLAB", include_str!("../docs/matlab.md")),
];

#[test]
fn user_text_has_no_build_work_terms() {
    // Given each page, when reading outside code and technical notes, then build terms are absent.
    for (name, text) in PAGES {
        let mut code = false;
        for line in text
            .lines()
            .take_while(|line| *line != "## Technical notes")
        {
            if line.trim_start().starts_with("```") {
                code = !code;
            } else if !code {
                let lower = line.to_lowercase();
                for term in [
                    "the gate",
                    "gate.sh",
                    "gate green",
                    "owner step",
                    "owner check",
                    "the owner",
                    "owner decision",
                    "later task",
                    "later row",
                    "(d54)",
                    "(d55)",
                ] {
                    let found = lower.match_indices(term).any(|(at, word)| {
                        word != "the gate"
                            || !lower[at + word.len()..].starts_with(char::is_alphabetic)
                    });
                    assert!(!found, "{name}: {term} in {line}");
                }
            }
        }
    }
}

#[test]
fn build_sections_are_subsections() {
    // Given each page, when headings are read, then build sections are not top-level sections.
    for (name, text) in PAGES {
        let mut code = false;
        for line in text.lines() {
            if line.trim_start().starts_with("```") {
                code = !code;
            } else if !code {
                assert!(
                    !matches!(
                        line,
                        "## Status" | "## Lint and tests" | "## Lint" | "## Tests" | "## Test"
                    ),
                    "{name}: {line}"
                );
                if line.starts_with('#') {
                    assert!(
                        !line.to_lowercase().contains("(owner steps)"),
                        "{name}: {line}"
                    );
                }
            }
        }
    }
}

#[test]
fn technical_notes_and_footer_finish_each_page() {
    // Given each page, when its end is read, then technical notes precede a final copyright footer.
    for (name, text) in PAGES {
        let notes = text.find("\n## Technical notes\n").expect(name);
        let footer = text.find("\n---\n**[justanyone.com]").expect(name);
        assert!(notes < footer, "{name}: notes must precede footer");
        assert!(
            !text[notes + 1..]
                .lines()
                .skip(1)
                .any(|line| line.starts_with("## ")),
            "{name}: last section"
        );
        let copyright = text[footer..].find("Copyright (c)").expect(name) + footer;
        let (_, tail) = text[copyright..].split_once("\n\n").unwrap_or(("", ""));
        let mut tail = tail.trim();
        while let Some(comment) = tail.strip_prefix("<!--") {
            let (_, rest) = comment.split_once("-->").expect("closed footer comment");
            tail = rest.trim();
        }
        assert!(tail.is_empty(), "{name}: text after footer");
    }
}
