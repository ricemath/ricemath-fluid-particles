//! Replay and route P tests of transient settling under Stokes drag.

mod common;

use ricemath_fluid_particles::transient::{
    stokes_relaxation_time, stokes_transient_distance, stokes_transient_velocity,
};
use ricemath_fluid_particles::{Error, Float};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    [
        counts(common::replay::<T, _>("stokes_relaxation_time", |_, a| {
            stokes_relaxation_time(a[0], a[1], a[2])
        })),
        counts(common::replay::<T, _>(
            "stokes_transient_velocity",
            |_, a| stokes_transient_velocity(a[0], a[1], a[2], a[3]),
        )),
        counts(common::replay::<T, _>(
            "stokes_transient_distance",
            |_, a| stokes_transient_distance(a[0], a[1], a[2], a[3]),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(24, 12), (117, 13), (117, 13)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(24, 12), (115, 13), (117, 13)]);
}

#[test]
fn constant_velocity() {
    let tau = 0.01_f64;
    let v = 0.3;
    for time in [1e-9, 1e-3, 0.004, 0.006, 0.1] {
        let velocity = stokes_transient_velocity(time, tau, v, v).unwrap();
        let distance = stokes_transient_distance(time, tau, v, v).unwrap();
        assert!((velocity - v).abs() <= 4.0 * f64::EPSILON * v);
        assert!((distance - v * time).abs() <= 8.0 * f64::EPSILON * v * time);
    }
}

#[test]
fn terminal_velocity_limit() {
    let tau = 0.01_f64;
    let terminal = 0.02;
    let velocity = stokes_transient_velocity(50.0 * tau, tau, 0.0, terminal).unwrap();
    assert!((velocity - terminal).abs() <= 4.0 * f64::EPSILON * terminal);
}

#[test]
fn distance_joins_at_half_relaxation_time() {
    let tau = 0.01_f64;
    let at_join = stokes_transient_distance(0.5 * tau, tau, 0.5, -0.1).unwrap();
    let below = stokes_transient_distance(0.5 * tau * (1.0 - 1e-12), tau, 0.5, -0.1).unwrap();
    assert!((below - at_join).abs() <= 1e-11 * at_join.abs());
}

#[test]
fn distance_derivative_is_velocity() {
    let tau = 0.01_f64;
    let h = 1e-4 * tau;
    for x in [0.3, 0.7, 3.0] {
        let time = x * tau;
        let above = stokes_transient_distance(time + h, tau, 0.5, -0.1).unwrap();
        let below = stokes_transient_distance(time - h, tau, 0.5, -0.1).unwrap();
        let derivative = (above - below) / (2.0 * h);
        let velocity = stokes_transient_velocity(time, tau, 0.5, -0.1).unwrap();
        assert!((derivative - velocity).abs() <= 1e-6 * velocity.abs());
    }
}

#[test]
fn relaxation_time_scaling() {
    let rho_particle = 2500.0_f64;
    let mu = 1e-3;
    for diameter in [1e-6, 1e-3] {
        let tau = stokes_relaxation_time(diameter, rho_particle, mu).unwrap();
        let ratio = tau * 18.0 * mu / (rho_particle * diameter * diameter);
        assert!((ratio - 1.0).abs() <= 8.0 * f64::EPSILON);
    }
}

#[test]
fn invalid_time_and_tau_are_named() {
    assert!(matches!(
        stokes_transient_velocity(-1.0_f64, 1.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "time", .. })
    ));
    assert!(matches!(
        stokes_transient_velocity(0.0_f64, 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "tau", .. })
    ));
}

#[test]
fn initial_conditions() {
    for v0 in [-0.5_f64, 0.0, 0.5] {
        assert_eq!(stokes_transient_velocity(0.0, 0.01, v0, -0.1), Ok(v0));
        assert_eq!(stokes_transient_distance(0.0, 0.01, v0, -0.1), Ok(0.0));
    }
}

#[test]
fn f32_agrees_with_f64() {
    let tau = 0.01_f32;
    let v0 = 0.5_f32;
    let terminal = -0.1_f32;
    for time in [1e-8_f32, 0.003, 0.005, 0.007, 0.03, 0.5] {
        let velocity = stokes_transient_velocity(time, tau, v0, terminal).unwrap();
        let distance = stokes_transient_distance(time, tau, v0, terminal).unwrap();
        let velocity64 = stokes_transient_velocity(
            f64::from(time),
            f64::from(tau),
            f64::from(v0),
            f64::from(terminal),
        )
        .unwrap();
        let distance64 = stokes_transient_distance(
            f64::from(time),
            f64::from(tau),
            f64::from(v0),
            f64::from(terminal),
        )
        .unwrap();
        assert!(
            (f64::from(velocity) - velocity64).abs()
                <= 16.0 * f64::from(f32::EPSILON) * velocity64.abs()
        );
        assert!(
            (f64::from(distance) - distance64).abs()
                <= 16.0 * f64::from(f32::EPSILON) * distance64.abs()
        );
    }
}
