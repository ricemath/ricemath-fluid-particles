//! Part 5: shape drag functions and transient functions with uncertain inputs.
//! Replays tests/data/uncertain_reference.tsv for these functions.
use super::*;
use ricemath_fluid_particles::{drag_shape::*, transient::*};

#[test]
fn part5_replay_hadamard_rybczynski_factor() {
    replay!(
        hadamard_rybczynski_factor,
        hadamard_rybczynski_factor_u,
        hadamard_rybczynski_factor_propagate,
        [0]
    );
}

#[test]
fn part5_replay_hadamard_rybczynski_drag_coefficient() {
    replay!(
        hadamard_rybczynski_drag_coefficient,
        hadamard_rybczynski_drag_coefficient_u,
        hadamard_rybczynski_drag_coefficient_propagate,
        [0, 1]
    );
}

#[test]
fn part5_replay_hadamard_rybczynski_terminal_velocity() {
    replay!(
        hadamard_rybczynski_terminal_velocity,
        hadamard_rybczynski_terminal_velocity_u,
        hadamard_rybczynski_terminal_velocity_propagate,
        [0, 1, 2, 3, 4, 5]
    );
}

#[test]
fn part5_replay_haider_levenspiel_shape_drag_coefficient() {
    replay!(
        haider_levenspiel_shape_drag_coefficient,
        haider_levenspiel_shape_drag_coefficient_u,
        haider_levenspiel_shape_drag_coefficient_propagate,
        [0, 1]
    );
}

#[test]
fn part5_replay_ganser_drag_coefficient() {
    replay!(
        ganser_drag_coefficient,
        ganser_drag_coefficient_u,
        ganser_drag_coefficient_propagate,
        [0, 1]
    );
}

#[test]
fn part5_replay_holzer_sommerfeld_drag_coefficient() {
    replay!(
        holzer_sommerfeld_drag_coefficient,
        holzer_sommerfeld_drag_coefficient_u,
        holzer_sommerfeld_drag_coefficient_propagate,
        [0, 1, 2]
    );
}

#[test]
fn part5_replay_tran_cong_drag_coefficient() {
    replay!(
        tran_cong_drag_coefficient,
        tran_cong_drag_coefficient_u,
        tran_cong_drag_coefficient_propagate,
        [0, 1, 2]
    );
}

#[test]
fn part5_replay_stokes_relaxation_time() {
    replay!(
        stokes_relaxation_time,
        stokes_relaxation_time_u,
        stokes_relaxation_time_propagate,
        [0, 1, 2]
    );
}

#[test]
fn part5_replay_stokes_transient_velocity() {
    replay!(
        stokes_transient_velocity,
        stokes_transient_velocity_u,
        stokes_transient_velocity_propagate,
        [0, 1, 2, 3]
    );
}

#[test]
fn part5_replay_stokes_transient_distance() {
    replay!(
        stokes_transient_distance,
        stokes_transient_distance_u,
        stokes_transient_distance_propagate,
        [0, 1, 2, 3]
    );
}

#[test]
fn part5_near_limit_warnings_and_range_errors() {
    let w = |r: Uncertain<f64>| r.warning.map(|w| w.input);
    let ex = Measured::<f64>::exact;
    assert_eq!(
        w(stokes_transient_velocity_u(m(1e-4, 0.6), ex(0.01), ex(1.0), ex(2.0)).unwrap()),
        Some("time")
    );
    assert_eq!(
        w(stokes_transient_distance_u(ex(0.05), m(0.01, 0.6), ex(1.0), ex(2.0)).unwrap()),
        Some("tau")
    );
    assert_eq!(
        w(stokes_transient_velocity_u(m(0.05, 0.01), m(0.01, 0.01), ex(1.0), ex(2.0)).unwrap()),
        None
    );
    assert_eq!(
        w(ganser_drag_coefficient_u(ex(10.0), m(0.99, 0.01)).unwrap()),
        Some("sphericity")
    );
    assert_eq!(
        w(ganser_drag_coefficient_u(m(9.9e4, 0.01), ex(0.5)).unwrap()),
        Some("re")
    );
    assert_eq!(
        w(haider_levenspiel_shape_drag_coefficient_u(ex(10.0), m(0.03, 0.1)).unwrap()),
        Some("sphericity")
    );
    assert_eq!(
        w(tran_cong_drag_coefficient_u(ex(10.0), ex(1.0), m(0.99, 0.01)).unwrap()),
        Some("circularity")
    );
    assert_eq!(
        w(holzer_sommerfeld_drag_coefficient_u(ex(10.0), ex(0.5), m(0.99, 0.01)).unwrap()),
        Some("crosswise_sphericity")
    );
    assert_eq!(
        w(hadamard_rybczynski_drag_coefficient_u(m(0.99, 0.01), ex(1.0)).unwrap()),
        Some("re")
    );
    assert_eq!(
        w(hadamard_rybczynski_factor_u(m(0.01, 0.5)).unwrap()),
        Some("viscosity_ratio")
    );
    // A nominal value outside the range is an error, as in the plain call.
    assert!(ganser_drag_coefficient_u(ex(2e5), ex(0.5)).is_err());
    assert!(ganser_drag_coefficient_u(ex(10.0), ex(1.5)).is_err());
    assert!(stokes_transient_velocity_u(ex(-1.0), ex(0.01), ex(1.0), ex(2.0)).is_err());
    // A bad std_dev names its input.
    let e = ganser_drag_coefficient_propagate([10.0, 0.5], [0.0, f64::NAN], None).unwrap_err();
    assert_eq!(
        e,
        UncertainError::BadStdDev {
            input: "sphericity"
        }
    );
}

#[test]
fn part5_no_slope_at_sphericity_one_and_density_difference() {
    let ex = Measured::<f64>::exact;
    for plain_ok in [
        ganser_drag_coefficient_u(ex(10.0), ex(1.0)).unwrap(),
        holzer_sommerfeld_drag_coefficient_u(ex(10.0), ex(1.0), ex(0.9)).unwrap(),
    ] {
        assert_eq!(plain_ok.std_dev, 0.0);
        assert!(plain_ok.value.is_finite());
    }
    // The exact value equals the plain result bit for bit at sphericity 1.
    assert_eq!(
        ganser_drag_coefficient_u(ex(10.0), ex(1.0))
            .unwrap()
            .value
            .to_bits(),
        ganser_drag_coefficient(10.0_f64, 1.0).unwrap().to_bits()
    );
    // Another input uncertain, sphericity exact at 1: the other slopes stay finite and exact.
    let r = ganser_drag_coefficient_u(m(10.0, 0.01), ex(1.0)).unwrap();
    assert!(r.std_dev > 0.0 && r.std_dev.is_finite());
    assert!(matches!(
        ganser_drag_coefficient_u(ex(10.0), m(1.0, 0.001)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        holzer_sommerfeld_drag_coefficient_u(ex(10.0), m(1.0, 0.001), ex(0.9)),
        Err(UncertainError::Unavailable(_))
    ));
    // The full gradient promise: unavailable also for exact inputs.
    assert!(matches!(
        ganser_drag_coefficient_propagate([10.0, 1.0], [0.0; 2], None),
        Err(UncertainError::Unavailable(_))
    ));
    // Equal densities: the difference has no single slope.
    let v = |rp: Measured<f64>, rf: Measured<f64>| {
        hadamard_rybczynski_terminal_velocity_u(ex(1e-4), rp, rf, ex(1e-3), ex(1e-3), ex(9.81))
    };
    assert_eq!(v(ex(1000.0), ex(1000.0)).unwrap().std_dev, 0.0);
    assert!(matches!(
        v(m(1000.0, 1e-4), ex(1000.0)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        v(m(1000.1, 1e-4), ex(1000.0)),
        Err(UncertainError::Unavailable(_))
    ));
}

#[test]
fn part5_fixed_seed_monte_carlo_five_functions_one_correlated() {
    let rel = 0.01;
    let n = 100_000;
    // Ganser, uncorrelated.
    let (re, p) = (10.0_f64, 0.7_f64);
    let r = ganser_drag_coefficient_u(m(re, rel), m(p, rel)).unwrap();
    let mc = mc_std(3, n, |st| {
        ganser_drag_coefficient(re * (1.0 + rel * normal(st)), p * (1.0 + rel * normal(st))).ok()
    });
    assert!(
        r.std_dev >= 0.99 * mc && r.std_dev <= 1.02 * mc,
        "{} {mc}",
        r.std_dev
    );
    // Holzer-Sommerfeld, uncorrelated.
    let r = holzer_sommerfeld_drag_coefficient_u(m(re, rel), m(p, rel), m(0.6, rel)).unwrap();
    let mc = mc_std(5, n, |st| {
        let (a, b, c) = (normal(st), normal(st), normal(st));
        holzer_sommerfeld_drag_coefficient(
            re * (1.0 + rel * a),
            p * (1.0 + rel * b),
            0.6 * (1.0 + rel * c),
        )
        .ok()
    });
    assert!(
        r.std_dev >= 0.99 * mc && r.std_dev <= 1.02 * mc,
        "{} {mc}",
        r.std_dev
    );
    // Tran-Cong, uncorrelated.
    let r = tran_cong_drag_coefficient_u(m(re, rel), m(1.5, rel), m(0.8, rel)).unwrap();
    let mc = mc_std(7, n, |st| {
        let (a, b, c) = (normal(st), normal(st), normal(st));
        tran_cong_drag_coefficient(
            re * (1.0 + rel * a),
            1.5 * (1.0 + rel * b),
            0.8 * (1.0 + rel * c),
        )
        .ok()
    });
    assert!(
        r.std_dev >= 0.99 * mc && r.std_dev <= 1.02 * mc,
        "{} {mc}",
        r.std_dev
    );
    // Hadamard-Rybczynski terminal velocity, uncorrelated.
    let x = [1e-4, 1000.0, 1.2, 1e-3, 2e-3, 9.81];
    let ms = x.map(|v| m(v, rel));
    let r =
        hadamard_rybczynski_terminal_velocity_u(ms[0], ms[1], ms[2], ms[3], ms[4], ms[5]).unwrap();
    let mc = mc_std(9, n, |st| {
        let mut y = x;
        for v in &mut y {
            *v *= 1.0 + rel * normal(st);
        }
        hadamard_rybczynski_terminal_velocity(y[0], y[1], y[2], y[3], y[4], y[5]).ok()
    });
    assert!(
        r.std_dev >= 0.99 * mc && r.std_dev <= 1.02 * mc,
        "{} {mc}",
        r.std_dev
    );
    // Transient distance, with correlated time and tau.
    let (t, tau, v0, vt) = (0.05_f64, 0.04_f64, -0.5_f64, 0.3_f64);
    let rho = 0.8_f64;
    let c = [
        [1.0, rho, 0.0, 0.0],
        [rho, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let sd = [t * rel, tau * rel, v0.abs() * rel, vt * rel];
    let r = stokes_transient_distance_propagate([t, tau, v0, vt], sd, Some(c)).unwrap();
    let mc = mc_std(11, n, |st| {
        let (z1, z2) = (normal(st), normal(st));
        let z2 = rho * z1 + (1.0 - rho * rho).sqrt() * z2;
        let (a, b) = (normal(st), normal(st));
        stokes_transient_distance(
            t + sd[0] * z1,
            tau + sd[1] * z2,
            v0 + sd[2] * a,
            vt + sd[3] * b,
        )
        .ok()
    });
    let s = r.output.std_dev;
    assert!(s >= 0.99 * mc && s <= 1.02 * mc, "{s} {mc}");
}

#[test]
fn part5_exact_inputs_and_matrix_checks() {
    let ex = Measured::<f64>::exact;
    let r = stokes_transient_velocity_u(ex(0.05), ex(0.01), ex(1.0), ex(2.0)).unwrap();
    assert_eq!(r.std_dev.to_bits(), 0);
    let p =
        stokes_transient_velocity_propagate([0.05_f64, 0.01, 1.0, 2.0], [0.0; 4], None).unwrap();
    assert!(p.gradient.iter().all(|g| g.is_finite() && *g != 0.0));
    let mut bad = [[1.0; 3]; 3];
    bad[0][1] = 0.5;
    assert!(matches!(
        stokes_relaxation_time_propagate([1e-4, 2650.0, 1e-3], [1e-6; 3], Some(bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    // The f32 form rounds once at the end.
    let r32 = ganser_drag_coefficient_u(
        Measured::new(10.0_f32, 0.1).unwrap(),
        Measured::new(0.7_f32, 0.007).unwrap(),
    );
    assert!(r32.unwrap().std_dev > 0.0);
}
