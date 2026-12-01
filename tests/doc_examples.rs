//! Runnable README and guide examples, using only the crate root API.

use ricemath_fluid_particles::{
    DragLaw, Error, archimedes_number, settling_velocity, stokes_drag_coefficient,
};

#[test]
fn readme_quick_start_settling_velocity_of_sand_in_water() {
    let v = settling_velocity(
        DragLaw::SchillerNaumann,
        1e-4,    // diameter, m
        2650.0,  // particle density, kg/m^3
        1000.0,  // fluid density, kg/m^3
        1e-3,    // dynamic viscosity, Pa s
        9.80665, // gravity, m/s^2
    )
    .unwrap();
    assert!(v > 0.0 && v < 0.02);
}

#[test]
fn readme_errors_out_of_range_and_invalid_input() {
    // Stokes' law is stated for Re <= 1 only.
    assert!(matches!(
        stokes_drag_coefficient(10.0_f64),
        Err(Error::OutOfRange { .. })
    ));
    // A zero diameter is not a physical input.
    assert!(matches!(
        archimedes_number(0.0_f64, 2650.0, 1000.0, 1e-3, 9.80665),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn readme_f32_same_call_as_f64() {
    assert_eq!(stokes_drag_coefficient(0.25_f32), Ok(96.0_f32));
    assert_eq!(stokes_drag_coefficient(0.25_f64), Ok(96.0_f64));
}

#[test]
fn guide_pages_have_matching_runnable_examples() {
    // Given each guide, when its Rust blocks are read, then each has a matching test body.
    let source = include_str!("doc_examples.rs");
    for page in [
        "drag-coefficient-of-a-sphere",
        "drag-coefficient-of-a-non-spherical-particle",
        "terminal-settling-velocity",
        "transient-settling-under-stokes-drag",
        "hindered-settling-and-bed-expansion",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/guide")
            .join(format!("{page}.md"));
        let guide = std::fs::read_to_string(path).unwrap();
        let mut blocks = 0;
        for block in guide.split("```rust\n").skip(1) {
            blocks += 1;
            let body = block.split_once("```").unwrap().0.trim_end();
            let indented = body.lines().map(|line| {
                if line.is_empty() { String::new() } else { format!("    {line}") }
            }).collect::<Vec<_>>().join("\n");
            let name = format!("guide_{}_block_{blocks}", page.replace('-', "_"));
            assert!(source.contains(&format!("fn {name}() {{\n{indented}\n}}")),
                "{page} block {blocks} must match its test body");
        }
        assert!(blocks > 0, "{page} needs a Rust example");
    }
}
