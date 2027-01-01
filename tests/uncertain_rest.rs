//! Independent derivatives and nominal-value checks for the remaining uncertainty forms.
use ricemath_fluid_particles::{law::*, particle_motion::*, uncertain::*};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-20), "{a} != {b}");
}

#[test]
fn dispatch_drag_matches_analytic_derivative_and_plain_bits() {
    // Given Stokes drag, when Re is measured, then u = 24 s / Re^2.
    let out = drag_coefficient_u(DragLaw::Stokes, m(0.5, 0.01)).unwrap();
    assert_eq!(
        out.value.to_bits(),
        drag_coefficient(DragLaw::Stokes, 0.5_f64)
            .unwrap()
            .to_bits()
    );
    close(out.std_dev, 24.0 * 0.01 / 0.25);
    let shape = DragLaw::Ganser {
        sphericity: m(0.8, 0.001),
    };
    let out = drag_coefficient_u(shape, m(10.0, 0.01)).unwrap();
    let expected = ricemath_fluid_particles::drag_shape::ganser_drag_coefficient_u(
        m(10.0, 0.01),
        m(0.8, 0.001),
    )
    .unwrap();
    assert_eq!(out, expected);
}

#[test]
fn settling_matches_stokes_derivatives_and_plain_bits() {
    // Given creeping flow, when independent physical inputs are measured, then the closed Stokes derivatives agree.
    let x = [0.001, 1100.0, 1000.0, 1.0, 9.81];
    let s = [1e-5, 1.0, 1.0, 0.01, 0.01];
    let plain = settling_velocity(DragLaw::Stokes, x[0], x[1], x[2], x[3], x[4]).unwrap();
    let out = settling_velocity_u(
        DragLaw::Stokes,
        m(x[0], s[0]),
        m(x[1], s[1]),
        m(x[2], s[2]),
        m(x[3], s[3]),
        m(x[4], s[4]),
    )
    .unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    let derivatives = [
        2.0 * plain / x[0],
        plain / (x[1] - x[2]),
        -plain / (x[1] - x[2]),
        -plain / x[3],
        plain / x[4],
    ];
    let sd = derivatives
        .iter()
        .zip(s)
        .fold(0.0_f64, |a, (d, s)| a.hypot(d * s));
    close(out.std_dev, sd);
    let e = Measured::<f32>::exact;
    let out = settling_velocity_u(
        DragLaw::Stokes,
        e(0.001),
        e(1100.0),
        e(1000.0),
        e(1.0),
        e(9.81),
    )
    .unwrap();
    assert_eq!(
        out.value.to_bits(),
        settling_velocity(DragLaw::Stokes, 0.001_f32, 1100.0, 1000.0, 1.0, 9.81)
            .unwrap()
            .to_bits()
    );
    assert_eq!(out.std_dev, 0.0);
}

#[test]
fn basset_sum_matches_each_analytic_derivative() {
    // Given two history samples, when samples and scalar inputs are measured, then the weighted-sum derivatives agree.
    let samples = [m(0.4, 0.01), m(0.9, 0.02)];
    let mut work = [0.0; 2];
    let out = basset_history_force_u(
        &samples,
        &mut work,
        m(0.1, 0.001),
        m(0.001, 1e-5),
        m(1000.0, 1.0),
        m(0.001, 1e-5),
    )
    .unwrap();
    let plain = basset_history_force(&[0.4_f64, 0.9], 0.1, 0.001, 1000.0, 0.001).unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    let factor = 1.5 * 1e-6 * core::f64::consts::PI.sqrt() / 0.1_f64.sqrt();
    let sd = [
        factor * 0.01,
        2.0 * factor * 0.02,
        plain * 0.001 / 0.2,
        2.0 * plain * 1e-5 / 0.001,
        plain / 2000.0,
        plain * 1e-5 / 0.002,
    ]
    .into_iter()
    .fold(0.0_f64, f64::hypot);
    close(out.std_dev, sd);
}

#[test]
fn invalid_nominals_and_short_work_are_rejected() {
    assert!(drag_coefficient_u(DragLaw::Stokes, m(-1.0, 0.01)).is_err());
    assert!(
        settling_velocity_u(
            DragLaw::Stokes,
            m(-1.0, 0.0),
            m(2.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.0)
        )
        .is_err()
    );
    assert!(
        basset_history_force_u(
            &[m(0.0, 0.1); 2],
            &mut [],
            m(1.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.0)
        )
        .is_err()
    );
}
