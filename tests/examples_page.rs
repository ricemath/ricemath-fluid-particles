//! Runs the Rust examples of docs/pages/examples.md and checks each printed result against its page.

use std::io::Write as _;
use std::path::Path;

type Example = fn(&mut Vec<u8>) -> std::io::Result<()>;

fn example_1(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::{DragLaw, settling_velocity};
    let speed = settling_velocity(
        DragLaw::SchillerNaumann,
        1e-4,    // diameter, m
        2650.0,  // particle density, kg/m^3
        1000.0,  // fluid density, kg/m^3
        1e-3,    // dynamic viscosity, Pa s
        9.80665, // gravity, m/s^2
    )
    .unwrap();
    writeln!(out, "Terminal speed = {speed} m/s")
}

fn example_2(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::stokes_relaxation_time;
    let tau = stokes_relaxation_time(1e-5, 2650.0, 1e-3).unwrap(); // diameter m; kg/m^3; Pa s
    writeln!(out, "Relaxation time = {tau} s")
}

fn example_3(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::{
        expanded_bed_voidage, hindered_settling_velocity, richardson_zaki_exponent,
    };
    let n = richardson_zaki_exponent(100.0, 0.0).unwrap(); // Re, dimensionless; wall ratio 0
    let terminal = 0.02; // isolated particle terminal speed, m/s
    let voidage = 0.7; // fluid volume fraction, dimensionless
    let velocity = hindered_settling_velocity(terminal, voidage, n).unwrap();
    let recovered = expanded_bed_voidage(velocity, terminal, n).unwrap();
    writeln!(
        out,
        "n = {n}; velocity = {velocity} m/s; voidage = {recovered}"
    )
}

fn example_4(out: &mut Vec<u8>) -> std::io::Result<()> {
    use ricemath_fluid_particles::schiller_naumann_drag_coefficient;
    let cd = schiller_naumann_drag_coefficient(100.0).unwrap(); // Re, dimensionless
    writeln!(out, "Cd = {cd}")
}

fn read_page() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !root.join("docs/pages").is_dir() {
        println!("docs/pages is not in this copy; the examples page check is skipped");
        return None;
    }
    Some(std::fs::read_to_string(path).unwrap())
}

fn printed_block(page: &str, number: usize) -> String {
    let block = page.split("```text\n").nth(number).unwrap();
    block.split("```").next().unwrap().trim().to_string()
}

#[test]
fn examples_page_rust_blocks_match_the_test_file() {
    // Given the page, when each Rust block is read, then the test file holds the same code.
    let Some(page) = read_page() else { return };
    let source = include_str!("examples_page.rs");
    let mut blocks = 0;
    for block in page.split("```rust\n").skip(1) {
        blocks += 1;
        let body = block.split_once("```").unwrap().0.trim_end();
        assert!(
            source.contains(body),
            "Rust block {blocks} must match the test file"
        );
    }
    assert!(blocks >= 3, "the page needs at least three Rust examples");
}

#[test]
fn examples_page_printed_results_match_the_code() {
    // Given each example, when its code runs, then its printed line is the page's printed block.
    let Some(page) = read_page() else { return };
    let examples: [Example; 4] = [example_1, example_2, example_3, example_4];
    for (index, run) in examples.iter().enumerate() {
        let mut out = Vec::new();
        run(&mut out).unwrap();
        let printed = String::from_utf8(out).unwrap();
        assert_eq!(
            printed_block(&page, index + 1),
            printed.trim(),
            "example {} must print the page result",
            index + 1
        );
    }
}
