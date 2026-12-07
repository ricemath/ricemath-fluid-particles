//! Tests that kill the mutants not caught before in `drag_shape`, `numbers` and `terminal`.
//! The inputs are powers of two and small integers, so the Stokes Reynolds number is
//! exactly 1 (the limit `STOKES_RE_MAX`) by exact arithmetic.

use ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity;
use ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity;
use ricemath_fluid_particles::{Error, stokes_terminal_velocity};

// d = 0.5, mu = 0.5, rho_f = 1, rho_p = 2, g = 36: v = 36 * 0.5 * 1 * 1 / 18 = 1 and
// Re = 1 * 1 * 0.5 / 0.5 = 1, all exact in binary floating point.
const D: f64 = 0.5;
const MU: f64 = 0.5;
const RHO_F: f64 = 1.0;
const RHO_P: f64 = 2.0;
const G: f64 = 36.0;

#[test]
fn stokes_reynolds_exactly_at_the_limit_is_accepted() {
    let v = stokes_terminal_velocity(D, RHO_P, RHO_F, MU, G).unwrap();
    assert_eq!(v.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn stokes_reynolds_above_the_limit_is_refused() {
    let r = stokes_terminal_velocity(D, RHO_P, RHO_F, MU, 2.0 * G);
    assert!(matches!(r, Err(Error::OutOfRange { .. })), "{r:?}");
}

#[test]
fn hadamard_rigid_limit_exactly_at_the_limit_is_accepted() {
    // mu_particle / mu = MAX / 0.5 overflows to infinity: the rigid-sphere factor 1,
    // so the speed is the Stokes speed 1 and Re is exactly 1.
    let v = hadamard_rybczynski_terminal_velocity(D, RHO_P, RHO_F, MU, f64::MAX, G).unwrap();
    assert_eq!(v.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn hadamard_bubble_above_the_limit_is_refused() {
    // Stokes Re is exactly 1 (accepted); an inviscid sphere (ratio 0) settles 1.5 times faster,
    // so Re = 1.5 is above the limit.
    let r = hadamard_rybczynski_terminal_velocity(D, RHO_P, RHO_F, MU, 0.0, G);
    assert!(
        matches!(r, Err(Error::OutOfRange { name: "re", .. })),
        "{r:?}"
    );
}

#[test]
fn hadamard_bubble_below_the_limit_is_accepted() {
    // g / 2 gives Stokes Re 0.5 and bubble Re 0.75, inside the range.
    let v = hadamard_rybczynski_terminal_velocity(D, RHO_P, RHO_F, MU, 0.0, G / 2.0).unwrap();
    assert!(v > 0.5 && v < 1.0, "{v}");
}

#[test]
fn ferguson_church_viscous_term_overflows() {
    // d*^2 / c1 = 1e600 / c1 is above f64::MAX for both c1 values; the inertial term is finite.
    // A larger c1 is a larger resistance, so the velocity must decrease.
    let d = 1e300_f64;
    let c2 = 1e-290_f64;
    let small_c1 = ferguson_church_dimensionless_velocity(d, 2e291, c2).unwrap();
    let large_c1 = ferguson_church_dimensionless_velocity(d, 5e291, c2).unwrap();
    assert!(small_c1.is_finite() && large_c1.is_finite());
    assert!(large_c1 < small_c1, "{large_c1} !< {small_c1}");
}

#[test]
fn ferguson_church_inertial_term_overflows() {
    // sqrt(d* / (0.75 c2)) is above f64::MAX for both tiny c2; the viscous term d*^2/c1 = 1e300.
    // A larger c2 is a larger resistance, so the velocity must decrease, and the result
    // stays below the viscous limit 1e300.
    let d = 1e300_f64;
    let c1 = 1e300_f64;
    let low_c2 = ferguson_church_dimensionless_velocity(d, c1, 5e-324).unwrap();
    let high_c2 = ferguson_church_dimensionless_velocity(d, c1, 1e-323).unwrap();
    assert!(high_c2 < low_c2, "{high_c2} !< {low_c2}");
    assert!(low_c2 < 1e300, "{low_c2}");
}
