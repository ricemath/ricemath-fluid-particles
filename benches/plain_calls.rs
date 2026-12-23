//! Dependency-free time per call of the three most used scalar functions.
//!
//! Measure: `cargo test --offline --locked --release --bench plain_calls -- --ignored --nocapture`
//! The documentation check (no timing) runs in the gate.

use core::hint::black_box;
use ricemath_fluid_particles::{
    particle_reynolds_number, schiller_naumann_drag_coefficient, stokes_terminal_velocity,
};
use std::time::Instant;

const CALLS: u32 = 2_000_000;
const SAMPLES: usize = 7;

fn median_ns(mut call: impl FnMut(f64) -> f64) -> f64 {
    let mut samples = Vec::new();
    for _ in 0..=SAMPLES {
        let start = Instant::now();
        let mut sum = 0.0;
        for i in 0..CALLS {
            sum += call(black_box(1.0 + f64::from(i % 64) * 1e-3));
        }
        black_box(sum);
        samples.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    samples.remove(0); // the first sample warms up
    samples.sort_by(f64::total_cmp);
    samples.get(SAMPLES / 2).copied().unwrap_or(0.0)
}

#[test]
#[ignore = "timing run; prints ns per call"]
fn measure_plain_calls() {
    let sn = median_ns(|re| black_box(schiller_naumann_drag_coefficient(re)).unwrap_or(0.0));
    let rn = median_ns(|v| {
        black_box(particle_reynolds_number(v * 1e-3, 1e-3, 1000.0, 1e-3)).unwrap_or(0.0)
    });
    let tv = median_ns(|d| {
        black_box(stokes_terminal_velocity(
            d * 1e-5,
            2500.0,
            1000.0,
            1e-3,
            9.81,
        ))
        .unwrap_or(0.0)
    });
    println!("schiller_naumann_drag_coefficient f64 {sn:.2}");
    println!("particle_reynolds_number f64 {rn:.2}");
    println!("stokes_terminal_velocity f64 {tv:.2}");
}

#[test]
fn plain_call_benchmark_is_documented() {
    // Given docs/benchmarks.md, when read, then it lists the three functions, the method and the command.
    let report = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(report.contains("--bench plain_calls"));
    for name in [
        "schiller_naumann_drag_coefficient",
        "particle_reynolds_number",
        "stokes_terminal_velocity",
    ] {
        let prefix = format!("| `{name}` | f64 |");
        let row = report.lines().find(|l| l.starts_with(&prefix)).unwrap();
        let cell = row.split('|').map(str::trim).nth(3).unwrap();
        let time: f64 = cell.parse().unwrap();
        assert!(time.is_finite() && time > 0.0);
    }
}
