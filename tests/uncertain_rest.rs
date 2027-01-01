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

#[test]
fn every_law_variant_preserves_nominal_bits_in_both_precisions() {
    // Given every law setting, when inputs are exact, then each uncertainty form preserves the plain bits.
    macro_rules! check {
        ($t:ty) => {{
            let laws: [DragLaw<$t>; 18] = [
                DragLaw::Stokes,
                DragLaw::Oseen,
                DragLaw::SchillerNaumann,
                DragLaw::CliftGauvin,
                DragLaw::HaiderLevenspiel,
                DragLaw::Morrison,
                DragLaw::Cheng,
                DragLaw::KhanRichardson,
                DragLaw::SwameeOjha,
                DragLaw::Rouse,
                DragLaw::EngelundHansen,
                DragLaw::Graf,
                DragLaw::MikhailovFreire,
                DragLaw::Almedeij,
                DragLaw::HolzerSommerfeld {
                    sphericity: 0.8,
                    crosswise_sphericity: 0.9,
                },
                DragLaw::TranCong {
                    diameter_ratio: 1.1,
                    circularity: 0.9,
                },
                DragLaw::HaiderLevenspielShape { sphericity: 0.8 },
                DragLaw::Ganser { sphericity: 0.8 },
            ];
            let e = Measured::<$t>::exact;
            for law in laws {
                let measured = match law {
                    DragLaw::HolzerSommerfeld {
                        sphericity,
                        crosswise_sphericity,
                    } => DragLaw::HolzerSommerfeld {
                        sphericity: e(sphericity),
                        crosswise_sphericity: e(crosswise_sphericity),
                    },
                    DragLaw::TranCong {
                        diameter_ratio,
                        circularity,
                    } => DragLaw::TranCong {
                        diameter_ratio: e(diameter_ratio),
                        circularity: e(circularity),
                    },
                    DragLaw::HaiderLevenspielShape { sphericity } => {
                        DragLaw::HaiderLevenspielShape {
                            sphericity: e(sphericity),
                        }
                    }
                    DragLaw::Ganser { sphericity } => DragLaw::Ganser {
                        sphericity: e(sphericity),
                    },
                    _ => match law {
                        DragLaw::Stokes => DragLaw::Stokes,
                        DragLaw::Oseen => DragLaw::Oseen,
                        DragLaw::SchillerNaumann => DragLaw::SchillerNaumann,
                        DragLaw::CliftGauvin => DragLaw::CliftGauvin,
                        DragLaw::HaiderLevenspiel => DragLaw::HaiderLevenspiel,
                        DragLaw::Morrison => DragLaw::Morrison,
                        DragLaw::Cheng => DragLaw::Cheng,
                        DragLaw::KhanRichardson => DragLaw::KhanRichardson,
                        DragLaw::SwameeOjha => DragLaw::SwameeOjha,
                        DragLaw::Rouse => DragLaw::Rouse,
                        DragLaw::EngelundHansen => DragLaw::EngelundHansen,
                        DragLaw::Graf => DragLaw::Graf,
                        DragLaw::MikhailovFreire => DragLaw::MikhailovFreire,
                        DragLaw::Almedeij => DragLaw::Almedeij,
                        _ => unreachable!(),
                    },
                };
                let drag = drag_coefficient_u(measured, e(0.5)).unwrap();
                assert_eq!(
                    drag.value.to_bits(),
                    drag_coefficient(law, 0.5).unwrap().to_bits()
                );
                assert_eq!(drag.std_dev, 0.0);
                let speed =
                    settling_velocity_u(measured, e(0.001), e(1100.0), e(1000.0), e(1.0), e(9.81))
                        .unwrap();
                assert_eq!(
                    speed.value.to_bits(),
                    settling_velocity(law, 0.001, 1100.0, 1000.0, 1.0, 9.81)
                        .unwrap()
                        .to_bits()
                );
                assert_eq!(speed.std_dev, 0.0);
            }
        }};
    }
    check!(f64);
    check!(f32);
}

#[test]
fn basset_long_history_weights_and_f32_bits() {
    // Given a longer history, when each independent sample varies, then linear superposition gives its exact derivative.
    let values = [0.3, -0.4, 0.7, 1.2, -0.2];
    let e = Measured::<f64>::exact;
    let samples = values.map(|v| m(v, 0.01));
    let out = basset_history_force_u(
        &samples,
        &mut [0.0; 5],
        e(0.2),
        e(0.002),
        e(998.0),
        e(0.001),
    )
    .unwrap();
    let expected = (0..5).fold(0.0_f64, |sd, i| {
        let mut unit = [0.0; 5];
        unit[i] = 1.0;
        let weight = basset_history_force(&unit, 0.2, 0.002, 998.0, 0.001).unwrap();
        sd.hypot(weight * 0.01)
    });
    close(out.std_dev, expected);
    let e = Measured::<f32>::exact;
    let mut work = [0.0; 3];
    let out = basset_history_force_u(
        &[e(0.2), e(-0.3), e(0.4)],
        &mut work,
        e(0.1),
        e(0.001),
        e(1000.0),
        e(0.001),
    )
    .unwrap();
    assert_eq!(
        out.value.to_bits(),
        basset_history_force(&[0.2_f32, -0.3, 0.4], 0.1, 0.001, 1000.0, 0.001)
            .unwrap()
            .to_bits()
    );
    assert_eq!(out.std_dev, 0.0);
}

#[test]
fn measured_shape_settling_agrees_with_fixed_seed_monte_carlo() {
    // Given a measured Ganser shape, when independent bounded errors are sampled, then first-order uncertainty agrees with fixed-seed Monte Carlo.
    let e = Measured::<f64>::exact;
    let out = settling_velocity_u(
        DragLaw::Ganser {
            sphericity: m(0.8, 1e-4),
        },
        e(0.001),
        e(1100.0),
        e(1000.0),
        e(1.0),
        e(9.81),
    )
    .unwrap();
    let mut seed = 417_u32;
    let mut sum = 0.0;
    let mut square = 0.0;
    for _ in 0..12_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let z = (f64::from(seed) / f64::from(u32::MAX) * 2.0 - 1.0) * 3.0_f64.sqrt();
        let v = settling_velocity(
            DragLaw::Ganser {
                sphericity: 0.8 + 1e-4 * z,
            },
            0.001,
            1100.0,
            1000.0,
            1.0,
            9.81,
        )
        .unwrap();
        let delta = v - out.value;
        sum += delta;
        square += delta * delta;
    }
    let sd = (square / 12_000.0 - (sum / 12_000.0).powi(2)).sqrt();
    assert!(
        (sd / out.std_dev - 1.0).abs() < 0.03,
        "{sd} {}",
        out.std_dev
    );
}

#[test]
fn positive_domain_crossings_warn_and_invalid_histories_fail() {
    // Given a two-sigma domain crossing, when propagation is finite, then the input is named in a warning.
    let e = Measured::<f64>::exact;
    let v = settling_velocity_u(
        DragLaw::Stokes,
        e(0.001),
        m(1100.0, 600.0),
        e(1000.0),
        e(1.0),
        e(9.81),
    )
    .unwrap();
    assert_eq!(v.warning.unwrap().input, "rho_particle");
    let f = basset_history_force_u(
        &[e(0.0), e(1.0)],
        &mut [0.0; 2],
        m(0.1, 0.06),
        e(0.001),
        e(1000.0),
        e(0.001),
    )
    .unwrap();
    assert_eq!(f.warning.unwrap().input, "dt");
    for samples in [&[][..], &[e(1.0)][..], &[e(f64::NAN), e(1.0)][..]] {
        let mut work = vec![0.0; samples.len()];
        assert!(
            basset_history_force_u(samples, &mut work, e(0.1), e(0.001), e(1000.0), e(0.001))
                .is_err()
        );
    }
}
