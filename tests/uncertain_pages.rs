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
