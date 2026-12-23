//! Given the `settling_velocity` text on the functions page, when it is read, then every drag
//! law it names is a `DragLaw` variant and every refusal it names is one the code makes.

use std::fs;

const ERROR_KINDS: &[&str] = &["InvalidInput", "OutOfRange", "NoValue"];

fn repo_file(path: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    fs::read_to_string(format!("{root}/{path}")).expect("read repository file")
}

/// Variant names of `pub enum DragLaw<T>` in src/law.rs (unit and struct variants).
fn drag_law_variants() -> Vec<String> {
    let src = repo_file("src/law.rs");
    let mut inside = false;
    let mut names = Vec::new();
    for line in src.lines() {
        if line.starts_with("pub enum DragLaw") {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line == "}" {
            break;
        }
        // Variants sit at four spaces of indentation; field lines are deeper.
        if let Some(rest) = line.strip_prefix("    ") {
            if rest.starts_with(|c: char| c.is_ascii_uppercase()) {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                names.push(name);
            }
        }
    }
    names
}

/// The text of the `settling_velocity` section of the functions page.
fn settling_section() -> String {
    let page = repo_file("docs/pages/functions.md");
    let start = page
        .find("### `settling_velocity`")
        .expect("settling_velocity section exists");
    let rest = &page[start + 1..];
    let end = rest.find("\n### ").map_or(rest.len(), |i| i + 1);
    page[start..start + 1 + end].to_string()
}

/// Every `DragLaw::Name` written in the section.
fn named_laws(section: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = section;
    while let Some(i) = rest.find("DragLaw::") {
        let after = &rest[i + "DragLaw::".len()..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        // Lowercase names are methods such as `DragLaw::re_max`, not variants.
        if name.starts_with(|c: char| c.is_ascii_uppercase()) {
            out.push(name);
        }
        rest = after;
    }
    out
}

#[test]
fn settling_velocity_names_only_real_drag_laws() {
    let variants = drag_law_variants();
    assert!(
        variants.len() >= 18,
        "expected the DragLaw enum, found {variants:?}"
    );
    let section = settling_section();

    // Ceylan has no DragLaw variant, so the section must not offer it as a choice.
    assert!(
        !section.contains("Ceylan"),
        "settling_velocity section names Ceylan, which is not a DragLaw variant"
    );

    // The section may name no variant at all (it takes any DragLaw); each one it does name must exist.
    let named = named_laws(&section);
    for law in &named {
        assert!(
            variants.iter().any(|v| v == law),
            "settling_velocity names DragLaw::{law}, which is not a variant"
        );
    }
}

/// Pages whose `law` help text must describe the `DragLaw` type, not a law the type lacks.
const PAGES: &[&str] = &[
    "README.md",
    "perl/lib/Math/RiceMath/FluidParticles.pm",
    "docs/ada.md",
    "docs/perl.md",
    "go/README.md",
    "cobol/README.md",
    "docs/pages/functions.md",
];

#[test]
fn every_page_names_only_real_drag_laws() {
    let variants = drag_law_variants();
    for page in PAGES {
        let text = repo_file(page);
        // A law is written as `Name`, C<Name> or DragLaw::Name. The function name
        // `ceylan_drag_coefficient` is not a law and stays allowed on every page.
        for form in [
            "`Ceylan`",
            "C<Ceylan>",
            "DragLaw::Ceylan",
            "is not allowed here",
        ] {
            assert!(
                !text.contains(form),
                "{page} still names the law {form}, which is not a DragLaw variant"
            );
        }
        for law in named_laws(&text) {
            assert!(
                variants.iter().any(|v| v == &law),
                "{page} names DragLaw::{law}, which is not a variant"
            );
        }
    }
}

#[test]
fn settling_velocity_refusals_are_real_error_kinds() {
    let section = settling_section();
    let fails = section
        .split("**It fails when:**")
        .nth(1)
        .and_then(|s| s.split("**Method:**").next())
        .expect("section has a fails-when list");

    let mut kinds = Vec::new();
    for part in fails.split('`').collect::<Vec<_>>().chunks(2) {
        // Error kinds are CamelCase; parameter names such as `diameter` are not refusals.
        if let Some(kind) = part.get(1) {
            if kind.starts_with(|c: char| c.is_ascii_uppercase()) {
                kinds.push(*kind);
            }
        }
    }
    assert!(!kinds.is_empty(), "fails-when list names no error");
    for kind in &kinds {
        assert!(
            ERROR_KINDS.contains(kind),
            "settling_velocity names the refusal `{kind}`, which the code does not return"
        );
    }

    let src = repo_file("src/law.rs");
    for kind in &kinds {
        assert!(
            src.contains(&format!("Error::{kind}")),
            "src/law.rs never returns Error::{kind}"
        );
    }
}
