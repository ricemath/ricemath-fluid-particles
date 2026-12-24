//! Given docs/go.md, when its structure is read, then a plain Go call comes first, a later section
//! shows the plain and U calls side by side, and it says that plain calls do not change.

fn page() -> String {
    std::fs::read_to_string("docs/go.md").expect("docs/go.md")
}

#[test]
fn plain_example_comes_before_any_uncertainty_text() {
    let doc = page();
    let section = doc.find("## Uncertainty calls").expect("section");
    let first_go = doc.find("```go").expect("a Go block");
    assert!(first_go < section);
    assert!(!doc[..section].to_lowercase().contains("uncertain"));
}

#[test]
fn later_section_shows_both_calls_and_states_plain_is_unchanged() {
    let doc = page();
    let tail = &doc[doc.find("## Uncertainty calls").expect("section")..];
    assert!(tail.contains("StokesDragCoefficient[float64](0.5)"));
    assert!(tail.contains("StokesDragCoefficientU(measured)"));
    assert!(tail.contains("plain calls do not change"));
}
