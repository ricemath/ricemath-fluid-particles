//! Given the uncertainty guide, when its Rust examples run, then each prints the text block after it.
use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_u;
use ricemath_fluid_particles::stokes_drag_coefficient;
use ricemath_fluid_particles::uncertain::Measured;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// The text blocks that directly follow a Rust block, in page order.
fn expected() -> Vec<&'static str> {
    PAGE.split("```rust\n")
        .skip(1)
        .map(|after| {
            let rest = after.split_once("```\n").unwrap().1;
            let text = rest.split_once("```text\n").unwrap().1;
            text.split_once("\n```").unwrap().0
        })
        .collect()
}

fn run_example(re: Measured<f64>) -> String {
    format!("{}", stokes_drag_coefficient_u(re).unwrap())
}

#[test]
fn the_guide_examples_print_the_text_after_them() {
    // Given the three Rust blocks of the page, when each runs, then it prints its text block.
    let want = expected();
    assert_eq!(want.len(), 3);
    assert_eq!(
        format!("{}", stokes_drag_coefficient(0.5_f64).unwrap()),
        want[0]
    );
    assert_eq!(run_example(Measured::new(0.5, 0.01).unwrap()), want[1]);
    assert_eq!(run_example(Measured::new(0.99, 0.01).unwrap()), want[2]);
}

#[test]
fn the_measured_value_has_the_bits_of_the_plain_value() {
    // Given the same nominal input, when both calls run, then the values are bit-equal.
    let plain = stokes_drag_coefficient(0.5_f64).unwrap();
    let measured = stokes_drag_coefficient_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
    assert_eq!(plain.to_bits(), measured.value.to_bits());
}

#[test]
fn the_second_section_says_nothing_changes_and_the_plain_call_comes_first() {
    // Given the page, when read, then section 2 is the no-change section and the plain call is first.
    let headers: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(headers[0], "## Without uncertainty nothing changes");
    let plain = PAGE.find("stokes_drag_coefficient(0.5_f64)").unwrap();
    let measured = PAGE.find("stokes_drag_coefficient_u(re)").unwrap();
    assert!(plain < measured);
}

#[test]
fn a_bad_std_dev_names_std_dev() {
    // Given a NaN standard deviation, when built, then the error names std_dev.
    let e = Measured::new(0.5_f64, f64::NAN).unwrap_err();
    assert!(e.to_string().contains("std_dev"));
}

#[test]
fn the_page_names_independence_for_javascript_perl_and_matlab() {
    // Given the page, when read, then the independence rule is stated.
    assert!(PAGE.contains("For JavaScript, Perl and MATLAB, the inputs count as independent."));
}

#[test]
fn readme_and_functions_page_link_the_guide() {
    // Given the README and the function page, when read, then each links the guide and the plain call comes first.
    let readme = include_str!("../README.md");
    let at = readme.find("## Numbers with an uncertainty").unwrap();
    assert!(at > readme.find("## Quick start").unwrap());
    assert!(readme[at..].contains("docs/guide/numbers-with-an-uncertainty.md"));
    assert_eq!(readme[..at].matches("uncertain").count(), 0);
    let functions = include_str!("../docs/pages/functions.md");
    assert!(functions.contains("numbers-with-an-uncertainty.md"));
    assert!(include_str!("../docs/guide/index.md").contains("numbers-with-an-uncertainty.md"));
}
