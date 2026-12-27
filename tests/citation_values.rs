//! Value tests for the derivations of the citation rows: each checks a starting equation or a
//! printed formula of `docs/methods/` on one input. Each runs in well under a second.

use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient;
use ricemath_fluid_particles::drag_shape::{
    hadamard_rybczynski_drag_coefficient, hadamard_rybczynski_factor,
    hadamard_rybczynski_terminal_velocity,
};
use ricemath_fluid_particles::fluid_particle::{
    davies_taylor_bubble_velocity, mendelson_bubble_velocity,
};
use ricemath_fluid_particles::particle_motion::{SphereInFluid, particle_trajectory_step};

fn close(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs().max(1e-300), "{a} vs {b}");
}

// Stokes operator E^2 on psi = f(r) sin^2 t, by central differences.
fn e2(f: &dyn Fn(f64) -> f64, r: f64, h: f64) -> f64 {
    (f(r + h) - 2.0 * f(r) + f(r - h)) / (h * h) - 2.0 * f(r) / (r * r)
}

#[test]
fn stokes_stream_function_solves_e4_and_no_slip() {
    let (u, big_r) = (1.0, 1.0);
    let f = |r: f64| 0.5 * u * r * r * (1.0 - 1.5 * big_r / r + 0.5 * big_r.powi(3) / r.powi(3));
    let h = 0.01;
    let g = |r: f64| e2(&f, r, h);
    for r in [1.5, 2.0, 3.0] {
        assert!(e2(&g, r, h).abs() < 1e-3, "E4 residual at {r}");
    }
    assert!(f(big_r).abs() < 1e-14);
    assert!(((f(big_r + 1e-6) - f(big_r - 1e-6)) / 2e-6).abs() < 1e-6);
    close(stokes_drag_coefficient(0.5_f64).unwrap(), 48.0, 1e-14);
}

#[test]
fn hadamard_rybczynski_matching_conditions_and_values() {
    let (u, r, k) = (1.0_f64, 1.0_f64, 2.0_f64);
    let a = -(u * r / 4.0) * (3.0 * k + 2.0) / (1.0 + k);
    let b = -u * r.powi(3) / 2.0 - a * r * r;
    let d = -(u * r / 2.0 + a) / (k * r.powi(3));
    let c = -d * r * r;
    close(
        u * r + a - b / (r * r),
        2.0 * c * r + 4.0 * d * r.powi(3),
        1e-13,
    );
    let out = -u - 2.0 * a / r + 4.0 * b / r.powi(3);
    close(out, k * 6.0 * d * r * r, 1e-13);
    let f = hadamard_rybczynski_factor(k).unwrap();
    close(f, 8.0 / 9.0, 1e-14);
    close(-8.0 * a / (6.0 * u * r), f, 1e-13);
    close(
        hadamard_rybczynski_drag_coefficient(0.5, k).unwrap(),
        48.0 * 8.0 / 9.0,
        1e-13,
    );
    let v = hadamard_rybczynski_terminal_velocity(1e-4, 1200.0, 1000.0, 1e-3, 2e-3, 9.81).unwrap();
    close(v, 200.0 * 9.81 * 1e-8 / (18.0 * 1e-3) / f, 1e-12);
}

#[test]
fn bubble_velocities_from_printed_formulas() {
    close(
        davies_taylor_bubble_velocity(0.04_f64, 9.81).unwrap(),
        (2.0 / 3.0) * (9.81_f64 * 0.04).sqrt(),
        1e-14,
    );
    let (d, rho, s, g) = (0.02_f64, 1000.0_f64, 0.072_f64, 9.81_f64);
    close(
        mendelson_bubble_velocity(d, rho, s, g).unwrap(),
        (2.0 * s / (rho * d) + g * d / 2.0).sqrt(),
        1e-14,
    );
}

#[test]
fn trajectory_step_reaches_stokes_settling_velocity() {
    // Stokes drag: Cd = 24/Re, so dv/dt = (rp-rf) g/m' - 18 mu v /(m' d^2) for the fall speed.
    let sphere = SphereInFluid {
        diameter: 1e-4_f64,
        rho_particle: 1200.0,
        rho_fluid: 1000.0,
        mu: 1e-3,
        g: 9.81,
        fluid_velocity: [0.0, 0.0],
    };
    let m = 1200.0 + 500.0;
    let (a, kk) = (200.0 * 9.81 / m, 18.0 * 1e-3 / (m * 1e-8));
    let dt = 1e-4;
    let s = particle_trajectory_step([0.0, 0.0, 0.0, 0.0], sphere, dt, |re| Ok(24.0 / re)).unwrap();
    close(s[3], a / kk * (1.0 - (-kk * dt).exp()), 1e-5);
}
