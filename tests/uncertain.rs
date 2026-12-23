//! Uncertainty contracts, independent derivative replay and propagation properties.
use ricemath_fluid_particles::{drag_basic::*, uncertain::*};

#[test]
fn measured_contract_and_plain_bits() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(Measured::new(1.0, bad).is_err());
    }
    let re = Measured::new(0.5_f64, 0.01).unwrap();
    let out = stokes_drag_coefficient_u(re).unwrap();
    assert_eq!(
        out.value.to_bits(),
        stokes_drag_coefficient(0.5_f64).unwrap().to_bits()
    );
    assert!((out.std_dev - 0.96).abs() < 1e-14);
    assert_eq!(
        stokes_drag_coefficient_u(Measured::exact(0.5_f64))
            .unwrap()
            .std_dev
            .to_bits(),
        0
    );
}

use ricemath_fluid_particles::{drag_curve::*, drag_simple::*, fluid_particle::*};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs().max(1e-290),
        "actual={actual:e}, expected={expected:e}"
    );
}

macro_rules! replay_drag {
    ($name:expr, $v:expr, $s:expr, $g:expr, $sd:expr, $plain:ident, $u:ident, $prop:ident) => {
        if $name == stringify!($u) || $name == stringify!($prop) {
            let re = $v[0];
            let sd = $s[0];
            let p = $prop([re], [sd], None).unwrap();
            close(p.gradient[0], $g[0], 1e-9);
            close(p.output.std_dev, $sd, 1e-9);
            let result = $u(Measured::new(re, sd).unwrap()).unwrap();
            assert_eq!(result.value.to_bits(), $plain(re).unwrap().to_bits());
            assert_eq!(result, p.output);
            assert_eq!($u(Measured::exact(re)).unwrap().std_dev.to_bits(), 0);
            let re32 = <f32 as ricemath_fluid_particles::Float>::from_f64(re);
            let sd32 = <f32 as ricemath_fluid_particles::Float>::from_f64(sd);
            let p32 = $prop([re32], [sd32], None).unwrap();
            assert_eq!(p32.output.value.to_bits(), $plain(re32).unwrap().to_bits());
            let p64 = $prop([f64::from(re32)], [f64::from(sd32)], None).unwrap();
            assert_eq!(
                p32.gradient[0].to_bits(),
                <f32 as ricemath_fluid_particles::Float>::from_f64(p64.gradient[0]).to_bits()
            );
            assert_eq!(
                p32.output.std_dev.to_bits(),
                <f32 as ricemath_fluid_particles::Float>::from_f64(p64.output.std_dev).to_bits()
            );
            continue;
        }
    };
}

#[test]
fn reference_replay_and_nominal_bits_all_functions() {
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let cells: Vec<_> = line.split('\t').collect();
        let name = cells[0];
        let parse = |column: usize| -> Vec<f64> {
            cells[column]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect()
        };
        let values = parse(1);
        let input_sd = parse(2);
        let gradient = parse(4);
        let output_sd = parse(5)[0];
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            stokes_drag_coefficient,
            stokes_drag_coefficient_u,
            stokes_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            oseen_drag_coefficient,
            oseen_drag_coefficient_u,
            oseen_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            schiller_naumann_drag_coefficient,
            schiller_naumann_drag_coefficient_u,
            schiller_naumann_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            clift_gauvin_drag_coefficient,
            clift_gauvin_drag_coefficient_u,
            clift_gauvin_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            haider_levenspiel_drag_coefficient,
            haider_levenspiel_drag_coefficient_u,
            haider_levenspiel_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            morrison_drag_coefficient,
            morrison_drag_coefficient_u,
            morrison_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            almedeij_drag_coefficient,
            almedeij_drag_coefficient_u,
            almedeij_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            ceylan_drag_coefficient,
            ceylan_drag_coefficient_u,
            ceylan_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            cheng_drag_coefficient,
            cheng_drag_coefficient_u,
            cheng_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            khan_richardson_drag_coefficient,
            khan_richardson_drag_coefficient_u,
            khan_richardson_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            swamee_ojha_drag_coefficient,
            swamee_ojha_drag_coefficient_u,
            swamee_ojha_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            rouse_drag_coefficient,
            rouse_drag_coefficient_u,
            rouse_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            engelund_hansen_drag_coefficient,
            engelund_hansen_drag_coefficient_u,
            engelund_hansen_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            graf_drag_coefficient,
            graf_drag_coefficient_u,
            graf_drag_coefficient_propagate
        );
        replay_drag!(
            name,
            values,
            input_sd,
            gradient,
            output_sd,
            mikhailov_freire_drag_coefficient,
            mikhailov_freire_drag_coefficient_u,
            mikhailov_freire_drag_coefficient_propagate
        );
        assert!(name.starts_with("eotvos_number_"));
        let v: [f64; 5] = values.try_into().unwrap();
        let sd: [f64; 5] = input_sd.try_into().unwrap();
        let p = eotvos_number_propagate(v, sd, None).unwrap();
        for (g, expected) in p.gradient.iter().zip(gradient) {
            close(*g, expected, 1e-9);
        }
        close(p.output.std_dev, output_sd, 1e-9);
        let [d, rp, rf, s, g] = v;
        let [ud, up, uf, us, ug] = sd;
        let m = |v, u| Measured::new(v, u).unwrap();
        let out = eotvos_number_u(m(d, ud), m(rp, up), m(rf, uf), m(s, us), m(g, ug)).unwrap();
        assert_eq!(out, p.output);
        assert_eq!(
            out.value.to_bits(),
            eotvos_number(d, rp, rf, s, g).unwrap().to_bits()
        );
        assert_eq!(
            eotvos_number_u(m(d, 0.0), m(rp, 0.0), m(rf, 0.0), m(s, 0.0), m(g, 0.0))
                .unwrap()
                .std_dev
                .to_bits(),
            0
        );
        let v32 = v.map(<f32 as ricemath_fluid_particles::Float>::from_f64);
        let s32 = sd.map(<f32 as ricemath_fluid_particles::Float>::from_f64);
        let f32 = eotvos_number_propagate(v32, s32, None).unwrap();
        let [d, rp, rf, s, g] = v32;
        assert_eq!(
            f32.output.value.to_bits(),
            eotvos_number(d, rp, rf, s, g).unwrap().to_bits()
        );
        let f64 = eotvos_number_propagate(v32.map(f64::from), s32.map(f64::from), None).unwrap();
        assert_eq!(
            f32.output.std_dev.to_bits(),
            <f32 as ricemath_fluid_particles::Float>::from_f64(f64.output.std_dev).to_bits()
        );
    }
}

#[test]
fn every_drag_input_limit_warns_and_nominal_outside_errors() {
    for (v, sd) in [(STOKES_RE_MAX, STOKES_RE_MAX * 0.01), (1e-6, 1e-6)] {
        let out = stokes_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(stokes_drag_coefficient_u(Measured::exact(STOKES_RE_MAX * 1.01)).is_err());
    assert!(stokes_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [(OSEEN_RE_MAX, OSEEN_RE_MAX * 0.01), (1e-6, 1e-6)] {
        let out = oseen_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(oseen_drag_coefficient_u(Measured::exact(OSEEN_RE_MAX * 1.01)).is_err());
    assert!(oseen_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [
        (SCHILLER_NAUMANN_RE_MAX, SCHILLER_NAUMANN_RE_MAX * 0.01),
        (1e-6, 1e-6),
    ] {
        let out = schiller_naumann_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(
        schiller_naumann_drag_coefficient_u(Measured::exact(SCHILLER_NAUMANN_RE_MAX * 1.01))
            .is_err()
    );
    assert!(schiller_naumann_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [
        (CLIFT_GAUVIN_RE_MAX, CLIFT_GAUVIN_RE_MAX * 0.01),
        (1e-6, 1e-6),
    ] {
        let out = clift_gauvin_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(clift_gauvin_drag_coefficient_u(Measured::exact(CLIFT_GAUVIN_RE_MAX * 1.01)).is_err());
    assert!(clift_gauvin_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [
        (HAIDER_LEVENSPIEL_RE_MAX, HAIDER_LEVENSPIEL_RE_MAX * 0.01),
        (1e-6, 1e-6),
    ] {
        let out = haider_levenspiel_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(
        haider_levenspiel_drag_coefficient_u(Measured::exact(HAIDER_LEVENSPIEL_RE_MAX * 1.01))
            .is_err()
    );
    assert!(haider_levenspiel_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [(MORRISON_RE_MAX, MORRISON_RE_MAX * 0.01), (1e-6, 1e-6)] {
        let out = morrison_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(morrison_drag_coefficient_u(Measured::exact(MORRISON_RE_MAX * 1.01)).is_err());
    assert!(morrison_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [(ALMEDEIJ_RE_MAX, ALMEDEIJ_RE_MAX * 0.01), (1e-6, 1e-6)] {
        let out = almedeij_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(almedeij_drag_coefficient_u(Measured::exact(ALMEDEIJ_RE_MAX * 1.01)).is_err());
    assert!(almedeij_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [(CEYLAN_RE_MAX, CEYLAN_RE_MAX * 0.01), (CEYLAN_RE_MIN, 0.01)] {
        let out = ceylan_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(ceylan_drag_coefficient_u(Measured::exact(CEYLAN_RE_MAX * 1.01)).is_err());
    assert!(ceylan_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [(CHENG_RE_MAX, CHENG_RE_MAX * 0.01), (1e-6, 1e-6)] {
        let out = cheng_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(cheng_drag_coefficient_u(Measured::exact(CHENG_RE_MAX * 1.01)).is_err());
    assert!(cheng_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [
        (KHAN_RICHARDSON_RE_MAX, KHAN_RICHARDSON_RE_MAX * 0.01),
        (1e-6, 1e-6),
    ] {
        let out = khan_richardson_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(
        khan_richardson_drag_coefficient_u(Measured::exact(KHAN_RICHARDSON_RE_MAX * 1.01)).is_err()
    );
    assert!(khan_richardson_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [
        (SWAMEE_OJHA_RE_MAX, SWAMEE_OJHA_RE_MAX * 0.01),
        (1e-6, 1e-6),
    ] {
        let out = swamee_ojha_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(swamee_ojha_drag_coefficient_u(Measured::exact(SWAMEE_OJHA_RE_MAX * 1.01)).is_err());
    assert!(swamee_ojha_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [(ROUSE_RE_MAX, ROUSE_RE_MAX * 0.01), (1e-6, 1e-6)] {
        let out = rouse_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(rouse_drag_coefficient_u(Measured::exact(ROUSE_RE_MAX * 1.01)).is_err());
    assert!(rouse_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [
        (ENGELUND_HANSEN_RE_MAX, ENGELUND_HANSEN_RE_MAX * 0.01),
        (1e-6, 1e-6),
    ] {
        let out = engelund_hansen_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(
        engelund_hansen_drag_coefficient_u(Measured::exact(ENGELUND_HANSEN_RE_MAX * 1.01)).is_err()
    );
    assert!(engelund_hansen_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [(GRAF_RE_MAX, GRAF_RE_MAX * 0.01), (1e-6, 1e-6)] {
        let out = graf_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(graf_drag_coefficient_u(Measured::exact(GRAF_RE_MAX * 1.01)).is_err());
    assert!(graf_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
    for (v, sd) in [
        (MIKHAILOV_FREIRE_RE_MAX, MIKHAILOV_FREIRE_RE_MAX * 0.01),
        (1e-6, 1e-6),
    ] {
        let out = mikhailov_freire_drag_coefficient_u(Measured::new(v, sd).unwrap()).unwrap();
        assert_eq!(out.warning.unwrap().input, "re");
    }
    assert!(
        mikhailov_freire_drag_coefficient_u(Measured::exact(MIKHAILOV_FREIRE_RE_MAX * 1.01))
            .is_err()
    );
    assert!(mikhailov_freire_drag_coefficient_u(Measured::exact(0.0_f64)).is_err());
}

#[test]
fn matrices_reject_invalid_and_accept_singular_psd() {
    let values = [0.5, 1.0, 9.0, 4.0, 2.0];
    let sd = [0.001; 5];
    let mut identity = [[0.0; 5]; 5];
    for (i, row) in identity.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    assert!(eotvos_number_propagate(values, sd, Some(identity)).is_ok());
    assert!(eotvos_number_propagate(values, sd, Some([[1.0; 5]; 5])).is_ok());
    for bad in [f64::NAN, f64::INFINITY, -0.1] {
        let mut s = sd;
        s[2] = bad;
        assert!(matches!(
            eotvos_number_propagate(values, s, None),
            Err(UncertainError::BadStdDev { input: "rho_fluid" })
        ));
    }
    for (i, j, value) in [
        (0, 0, 0.9),
        (1, 2, 0.5),
        (1, 1, f64::NAN),
        (1, 1, f64::INFINITY),
    ] {
        let mut c = identity;
        c[i][j] = value;
        assert!(matches!(
            eotvos_number_propagate(values, sd, Some(c)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let mut indefinite = identity;
    for (i, j) in [(0, 1), (1, 0), (0, 2), (2, 0), (1, 2), (2, 1)] {
        indefinite[i][j] = -0.9;
    }
    assert!(matches!(
        eotvos_number_propagate(values, sd, Some(indefinite)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let mut c = identity;
    c[1][2] = 1.0;
    c[2][1] = 1.0;
    let p = eotvos_number_propagate(values, [0.0, 0.1, 0.1, 0.0, 0.0], Some(c)).unwrap();
    assert_eq!(p.output.std_dev.to_bits(), 0);
    assert!(stokes_drag_coefficient_propagate([0.5_f64], [0.1], Some([[0.9]])).is_err());
}

#[test]
fn eotvos_limits_and_density_no_slope() {
    let values = [0.5, 1.0, 9.0, 4.0, 2.0];
    let names = [
        "diameter",
        "rho_particle",
        "rho_fluid",
        "surface_tension",
        "g",
    ];
    for (i, name) in names.iter().enumerate() {
        let mut sd = [0.0; 5];
        sd[i] = values[i];
        let out = eotvos_number_propagate(values, sd, None);
        if i == 2 {
            assert!(out.is_err());
        } else {
            assert_eq!(out.unwrap().output.warning.unwrap().input, *name);
        }
        let mut invalid = values;
        invalid[i] = 0.0;
        assert!(eotvos_number_propagate(invalid, [0.0; 5], None).is_err());
    }
    let exact = Measured::<f64>::exact;
    let v = [0.5_f64, 1.0, 1.0, 4.0, 2.0];
    assert!(eotvos_number_propagate(v, [0.0; 5], None).is_err());
    assert_eq!(
        eotvos_number_u(exact(0.5), exact(1.0), exact(1.0), exact(4.0), exact(2.0))
            .unwrap()
            .std_dev
            .to_bits(),
        0
    );
    assert_eq!(
        eotvos_number_u(
            Measured::new(0.5, 0.01).unwrap(),
            exact(1.0),
            exact(1.0),
            exact(4.0),
            exact(2.0)
        )
        .unwrap()
        .std_dev
        .to_bits(),
        0
    );
    for delta in [-0.01, 0.0, 0.01] {
        assert!(
            eotvos_number_propagate(
                [0.5, 1.0 + delta, 1.0, 4.0, 2.0],
                [0.0, 0.01, 0.0, 0.0, 0.0],
                None
            )
            .is_err()
        );
    }
    assert!(matches!(
        stokes_drag_coefficient_propagate([1e-200_f64], [1e-202], None),
        Err(UncertainError::Unavailable(_))
    ));
    assert_eq!(
        stokes_drag_coefficient_u(exact(1e-200_f64))
            .unwrap()
            .std_dev
            .to_bits(),
        0
    );
}

// Deterministic normal samples from a fixed-state xorshift and Box-Muller transform.
fn normal(state: &mut u64) -> f64 {
    let mut uniform = || {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        let high = u32::try_from(*state >> 32).unwrap();
        (f64::from(high) + 0.5) / 4_294_967_296.0
    };
    (-2.0 * uniform().ln()).sqrt() * (core::f64::consts::TAU * uniform()).cos()
}

#[test]
fn fixed_seed_monte_carlo_five_functions_including_correlated_eotvos() {
    let mut state = 0x00ab_cdef_0123_4567;
    let stokes_plain: fn(f64) -> Result<f64, ricemath_fluid_particles::Error> =
        stokes_drag_coefficient;
    let stokes_prop: fn(
        [f64; 1],
        [f64; 1],
        Option<[[f64; 1]; 1]>,
    ) -> Result<Propagated<f64, 1>, UncertainError> = stokes_drag_coefficient_propagate;
    for (mean, sd, plain, prop) in [
        (0.5, 0.001, stokes_plain, stokes_prop),
        (
            50.0,
            0.1,
            schiller_naumann_drag_coefficient::<f64>,
            schiller_naumann_drag_coefficient_propagate::<f64>,
        ),
        (
            50.0,
            0.1,
            morrison_drag_coefficient::<f64>,
            morrison_drag_coefficient_propagate::<f64>,
        ),
        (
            50.0,
            0.1,
            almedeij_drag_coefficient::<f64>,
            almedeij_drag_coefficient_propagate::<f64>,
        ),
    ] {
        let mut sum = 0.0;
        let mut squares = 0.0;
        let center = plain(mean).unwrap();
        for _ in 0..30_000 {
            let v = plain(mean + sd * normal(&mut state)).unwrap() - center;
            sum += v;
            squares += v * v;
        }
        let mc = (squares / 30_000.0 - (sum / 30_000.0).powi(2)).sqrt();
        close(prop([mean], [sd], None).unwrap().output.std_dev, mc, 0.02);
    }
    let values = [0.5, 1.0, 9.0, 4.0, 2.0];
    let sd = [0.001, 0.002, 0.003, 0.0, 0.0];
    let c = [
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.6, 0.0, 0.0],
        [0.0, 0.6, 1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1.0],
    ];
    let p = eotvos_number_propagate(values, sd, Some(c)).unwrap();
    let mut sum = 0.0;
    let mut squares = 0.0;
    for _ in 0..30_000 {
        let z1 = normal(&mut state);
        let z2 = normal(&mut state);
        let z3 = normal(&mut state);
        let v = eotvos_number(
            0.5 + 0.001 * z1,
            1.0 + 0.002 * z2,
            9.0 + 0.003 * (0.6 * z2 + 0.8 * z3),
            4.0,
            2.0,
        )
        .unwrap()
            - p.output.value;
        sum += v;
        squares += v * v;
    }
    close(
        p.output.std_dev,
        (squares / 30_000.0 - (sum / 30_000.0).powi(2)).sqrt(),
        0.02,
    );
}

#[test]
fn displays_include_warnings_and_error_details() {
    let result = stokes_drag_coefficient_u(Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
    assert_eq!(result.to_string(), "24 +/- 0.24 (warning: near_limit: re)");
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert!(
        UncertainError::BadStdDev { input: "re" }
            .to_string()
            .contains("`re`")
    );
    assert_eq!(Unavailable { reason: "re" }.to_string(), "unavailable: re");
}
