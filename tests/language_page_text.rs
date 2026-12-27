//! Given the language pages, when read, then user instructions precede build notes.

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
                        !lower[at + word.len()..].starts_with(char::is_alphabetic)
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
        let tail = tail.trim();
        assert!(
            tail.is_empty() || (tail.starts_with("<!--") && tail.ends_with("-->")),
            "{name}: text after footer"
        );
    }
}
