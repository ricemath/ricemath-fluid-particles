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

type Plain64 = fn(f64) -> Result<f64, ricemath_fluid_particles::Error>;
type Plain32 = fn(f32) -> Result<f32, ricemath_fluid_particles::Error>;
type U64 = fn(Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;
type U32 = fn(Measured<f32>) -> Result<Uncertain<f32>, UncertainError>;
type Prop64 =
    fn([f64; 1], [f64; 1], Option<[[f64; 1]; 1]>) -> Result<Propagated<f64, 1>, UncertainError>;
type Prop32 =
    fn([f32; 1], [f32; 1], Option<[[f32; 1]; 1]>) -> Result<Propagated<f32, 1>, UncertainError>;
struct DragCase {
    name: &'static str,
    min: f64,
    max: f64,
    plain: Plain64,
    measured: U64,
    propagate: Prop64,
    plain32: Plain32,
    measured32: U32,
    propagate32: Prop32,
}
macro_rules! case {
    ($plain:ident, $u:ident, $prop:ident, $min:expr, $max:ident) => {
        DragCase {
            name: stringify!($plain),
            min: $min,
            max: $max,
            plain: $plain,
            measured: $u,
            propagate: $prop,
            plain32: $plain,
            measured32: $u,
            propagate32: $prop,
        }
    };
}
const DRAG_CASES: [DragCase; 15] = [
    case!(
        stokes_drag_coefficient,
        stokes_drag_coefficient_u,
        stokes_drag_coefficient_propagate,
        0.0,
        STOKES_RE_MAX
    ),
    case!(
        oseen_drag_coefficient,
        oseen_drag_coefficient_u,
        oseen_drag_coefficient_propagate,
        0.0,
        OSEEN_RE_MAX
    ),
    case!(
        schiller_naumann_drag_coefficient,
        schiller_naumann_drag_coefficient_u,
        schiller_naumann_drag_coefficient_propagate,
        0.0,
        SCHILLER_NAUMANN_RE_MAX
    ),
    case!(
        clift_gauvin_drag_coefficient,
        clift_gauvin_drag_coefficient_u,
        clift_gauvin_drag_coefficient_propagate,
        0.0,
        CLIFT_GAUVIN_RE_MAX
    ),
    case!(
        haider_levenspiel_drag_coefficient,
        haider_levenspiel_drag_coefficient_u,
        haider_levenspiel_drag_coefficient_propagate,
        0.0,
        HAIDER_LEVENSPIEL_RE_MAX
    ),
    case!(
        morrison_drag_coefficient,
        morrison_drag_coefficient_u,
        morrison_drag_coefficient_propagate,
        0.0,
        MORRISON_RE_MAX
    ),
    case!(
        almedeij_drag_coefficient,
        almedeij_drag_coefficient_u,
        almedeij_drag_coefficient_propagate,
        0.0,
        ALMEDEIJ_RE_MAX
    ),
    case!(
        ceylan_drag_coefficient,
        ceylan_drag_coefficient_u,
        ceylan_drag_coefficient_propagate,
        CEYLAN_RE_MIN,
        CEYLAN_RE_MAX
    ),
    case!(
        cheng_drag_coefficient,
        cheng_drag_coefficient_u,
        cheng_drag_coefficient_propagate,
        0.0,
        CHENG_RE_MAX
    ),
    case!(
        khan_richardson_drag_coefficient,
        khan_richardson_drag_coefficient_u,
        khan_richardson_drag_coefficient_propagate,
        0.0,
        KHAN_RICHARDSON_RE_MAX
    ),
    case!(
        swamee_ojha_drag_coefficient,
        swamee_ojha_drag_coefficient_u,
        swamee_ojha_drag_coefficient_propagate,
        0.0,
        SWAMEE_OJHA_RE_MAX
    ),
    case!(
        rouse_drag_coefficient,
        rouse_drag_coefficient_u,
        rouse_drag_coefficient_propagate,
        0.0,
        ROUSE_RE_MAX
    ),
    case!(
        engelund_hansen_drag_coefficient,
        engelund_hansen_drag_coefficient_u,
        engelund_hansen_drag_coefficient_propagate,
        0.0,
        ENGELUND_HANSEN_RE_MAX
    ),
    case!(
        graf_drag_coefficient,
        graf_drag_coefficient_u,
        graf_drag_coefficient_propagate,
        0.0,
        GRAF_RE_MAX
    ),
    case!(
        mikhailov_freire_drag_coefficient,
        mikhailov_freire_drag_coefficient_u,
        mikhailov_freire_drag_coefficient_propagate,
        0.0,
        MIKHAILOV_FREIRE_RE_MAX
    ),
];

fn reference_rows() -> impl Iterator<Item = Vec<&'static str>> {
    include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .map(|s| s.split('\t').collect())
}
fn numbers(cells: &[&str], column: usize) -> Vec<f64> {
    cells[column]
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect()
}

#[test]
fn reference_replay_and_nominal_bits_all_functions() {
    for case in DRAG_CASES {
        let mut count = 0;
        for cells in reference_rows().filter(|c| {
            c[0].strip_suffix("_u")
                .or_else(|| c[0].strip_suffix("_propagate"))
                == Some(case.name)
        }) {
            count += 1;
            let re = numbers(&cells, 1)[0];
            let sd = numbers(&cells, 2)[0];
            let p = (case.propagate)([re], [sd], None).unwrap();
            close(p.gradient[0], numbers(&cells, 4)[0], 1e-9);
            close(p.output.std_dev, numbers(&cells, 5)[0], 1e-9);
            let result = (case.measured)(Measured::new(re, sd).unwrap()).unwrap();
            assert_eq!(result.value.to_bits(), (case.plain)(re).unwrap().to_bits());
            assert_eq!(result, p.output);
            assert_eq!(
                (case.measured)(Measured::exact(re))
                    .unwrap()
                    .std_dev
                    .to_bits(),
                0
            );
            let re32 = <f32 as ricemath_fluid_particles::Float>::from_f64(re);
            let sd32 = <f32 as ricemath_fluid_particles::Float>::from_f64(sd);
            let p32 = (case.propagate32)([re32], [sd32], None).unwrap();
            let u32 = (case.measured32)(Measured::new(re32, sd32).unwrap()).unwrap();
            assert_eq!(u32, p32.output);
            assert_eq!(
                p32.output.value.to_bits(),
                (case.plain32)(re32).unwrap().to_bits()
            );
            let p64 = (case.propagate)([f64::from(re32)], [f64::from(sd32)], None).unwrap();
            assert_eq!(
                p32.gradient[0].to_bits(),
                <f32 as ricemath_fluid_particles::Float>::from_f64(p64.gradient[0]).to_bits()
            );
            assert_eq!(
                p32.output.std_dev.to_bits(),
                <f32 as ricemath_fluid_particles::Float>::from_f64(p64.output.std_dev).to_bits()
            );
        }
        assert!(count >= 6, "missing oracle rows for {}", case.name);
    }
}

#[test]
fn eotvos_reference_and_bits() {
    for cells in reference_rows().filter(|c| c[0].starts_with("eotvos_number_")) {
        let values = numbers(&cells, 1);
        let input_sd = numbers(&cells, 2);
        let gradient = numbers(&cells, 4);
        let output_sd = numbers(&cells, 5)[0];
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
    for case in DRAG_CASES {
        let lower = case.min.max(1e-6);
        for (v, sd) in [(case.max, case.max * 0.01), (lower, lower)] {
            let out = (case.measured)(Measured::new(v, sd).unwrap()).unwrap();
            assert_eq!(out.warning.unwrap().input, "re");
        }
        assert!((case.measured)(Measured::exact(case.max * 1.01)).is_err());
        assert!((case.measured)(Measured::exact(0.0)).is_err());
    }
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
    let stokes_prop: Prop64 = stokes_drag_coefficient_propagate;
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

// ---- Part 2: fluid_particle and fluidization ----
use ricemath_fluid_particles::fluidization::*;

fn near_zero_or_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * expected.abs() + 1e-40,
        "actual={actual:e}, expected={expected:e}"
    );
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the test rounds an f64 reference input to the nearest f32"
)]
fn narrow(v: f64) -> f32 {
    v as f32
}

macro_rules! replay {
    ($plain:ident, $u:ident, $prop:ident, [$($i:literal),*]) => {{
        let mut count = 0;
        for cells in reference_rows().filter(|c| c[0] == concat!(stringify!($plain), "_propagate")) {
            count += 1;
            let x: [f64; [$($i),*].len()] = numbers(&cells, 1).try_into().unwrap();
            let sd: [f64; [$($i),*].len()] = numbers(&cells, 2).try_into().unwrap();
            let p = $prop(x, sd, None).unwrap();
            for (g, e) in p.gradient.iter().zip(numbers(&cells, 4)) {
                near_zero_or_close(*g, e);
            }
            near_zero_or_close(p.output.std_dev, numbers(&cells, 5)[0]);
            let r = $u($(Measured::new(x[$i], sd[$i]).unwrap()),*).unwrap();
            assert_eq!(r.value.to_bits(), $plain($(x[$i]),*).unwrap().to_bits());
            assert_eq!(r.std_dev.to_bits(), p.output.std_dev.to_bits());
            let exact = $u($(Measured::exact(x[$i])),*).unwrap();
            assert_eq!(exact.std_dev.to_bits(), 0);
            // f32: the value is the plain f32 value; derivatives come from f64.
            let r32 = $u($(Measured::new(narrow(x[$i]), narrow(sd[$i])).unwrap()),*).unwrap();
            assert_eq!(r32.value.to_bits(), $plain($(narrow(x[$i])),*).unwrap().to_bits());
        }
        assert!(count >= 2, "oracle rows for {}", stringify!($plain));
    }};
}

#[test]
fn part2_replay_morton_number() {
    replay!(
        morton_number,
        morton_number_u,
        morton_number_propagate,
        [0, 1, 2, 3, 4]
    );
}

#[test]
fn part2_replay_mendelson_bubble_velocity() {
    replay!(
        mendelson_bubble_velocity,
        mendelson_bubble_velocity_u,
        mendelson_bubble_velocity_propagate,
        [0, 1, 2, 3]
    );
}

#[test]
fn part2_replay_davies_taylor_bubble_velocity() {
    replay!(
        davies_taylor_bubble_velocity,
        davies_taylor_bubble_velocity_u,
        davies_taylor_bubble_velocity_propagate,
        [0, 1]
    );
}

#[test]
fn part2_replay_bubble_drag_coefficient_tomiyama_clean() {
    replay!(
        bubble_drag_coefficient_tomiyama_clean,
        bubble_drag_coefficient_tomiyama_clean_u,
        bubble_drag_coefficient_tomiyama_clean_propagate,
        [0, 1]
    );
}

#[test]
fn part2_replay_bubble_drag_coefficient_tomiyama_contaminated() {
    replay!(
        bubble_drag_coefficient_tomiyama_contaminated,
        bubble_drag_coefficient_tomiyama_contaminated_u,
        bubble_drag_coefficient_tomiyama_contaminated_propagate,
        [0, 1]
    );
}

#[test]
fn part2_replay_distorted_drag_coefficient_ishii_zuber() {
    replay!(
        distorted_drag_coefficient_ishii_zuber,
        distorted_drag_coefficient_ishii_zuber_u,
        distorted_drag_coefficient_ishii_zuber_propagate,
        [0]
    );
}

#[test]
fn part2_replay_grace_terminal_velocity() {
    replay!(
        grace_terminal_velocity,
        grace_terminal_velocity_u,
        grace_terminal_velocity_propagate,
        [0, 1, 2, 3, 4, 5]
    );
}

#[test]
fn part2_replay_wen_yu_voidage_inertial() {
    replay!(
        wen_yu_voidage_inertial,
        wen_yu_voidage_inertial_u,
        wen_yu_voidage_inertial_propagate,
        [0]
    );
}

#[test]
fn part2_replay_wen_yu_voidage_viscous() {
    replay!(
        wen_yu_voidage_viscous,
        wen_yu_voidage_viscous_u,
        wen_yu_voidage_viscous_propagate,
        [0]
    );
}

#[test]
fn part2_replay_fluidized_bed_pressure_drop() {
    replay!(
        fluidized_bed_pressure_drop,
        fluidized_bed_pressure_drop_u,
        fluidized_bed_pressure_drop_propagate,
        [0, 1, 2, 3, 4]
    );
}

#[test]
fn part2_replay_bed_height_at_voidage() {
    replay!(
        bed_height_at_voidage,
        bed_height_at_voidage_u,
        bed_height_at_voidage_propagate,
        [0, 1, 2]
    );
}

#[test]
fn part2_replay_ergun_minimum_fluidization_reynolds() {
    replay!(
        ergun_minimum_fluidization_reynolds,
        ergun_minimum_fluidization_reynolds_u,
        ergun_minimum_fluidization_reynolds_propagate,
        [0, 1, 2]
    );
}

#[test]
fn part2_replay_wen_yu_minimum_fluidization_reynolds() {
    replay!(
        wen_yu_minimum_fluidization_reynolds,
        wen_yu_minimum_fluidization_reynolds_u,
        wen_yu_minimum_fluidization_reynolds_propagate,
        [0]
    );
}

#[test]
fn part2_replay_chitester_minimum_fluidization_reynolds() {
    replay!(
        chitester_minimum_fluidization_reynolds,
        chitester_minimum_fluidization_reynolds_u,
        chitester_minimum_fluidization_reynolds_propagate,
        [0]
    );
}

#[test]
fn part2_replay_grace_minimum_fluidization_reynolds() {
    replay!(
        grace_minimum_fluidization_reynolds,
        grace_minimum_fluidization_reynolds_u,
        grace_minimum_fluidization_reynolds_propagate,
        [0]
    );
}

#[test]
fn part2_replay_richardson_minimum_fluidization_reynolds() {
    replay!(
        richardson_minimum_fluidization_reynolds,
        richardson_minimum_fluidization_reynolds_u,
        richardson_minimum_fluidization_reynolds_propagate,
        [0]
    );
}

fn m(v: f64, rel: f64) -> Measured<f64> {
    Measured::new(v, v * rel).unwrap()
}

#[test]
fn part2_near_limit_warnings_and_errors() {
    let w = |r: Uncertain<f64>| r.warning.map(|w| w.input);
    let ex = Measured::exact;
    assert_eq!(
        w(distorted_drag_coefficient_ishii_zuber_u(m(9.0, 0.6)).unwrap()),
        Some("eotvos")
    );
    assert_eq!(
        w(distorted_drag_coefficient_ishii_zuber_u(m(9.0, 0.01)).unwrap()),
        None
    );
    assert!(distorted_drag_coefficient_ishii_zuber_u(m(0.0, 0.1)).is_err());
    assert_eq!(
        w(davies_taylor_bubble_velocity_u(m(1.0, 0.01), m(9.0, 0.6)).unwrap()),
        Some("g")
    );
    assert_eq!(
        w(bed_height_at_voidage_u(ex(1.0), m(0.4, 0.01), m(0.9, 0.06)).unwrap()),
        Some("voidage")
    );
    assert_eq!(
        w(wen_yu_voidage_inertial_u(m(0.08, 0.1)).unwrap()),
        Some("sphericity")
    );
    assert_eq!(
        w(wen_yu_voidage_viscous_u(m(0.9, 0.06)).unwrap()),
        Some("sphericity")
    );
    assert_eq!(
        w(ergun_minimum_fluidization_reynolds_u(m(10.0, 0.6), ex(0.4), ex(0.8)).unwrap()),
        Some("ar")
    );
    assert_eq!(
        w(wen_yu_minimum_fluidization_reynolds_u(m(10.0, 0.6)).unwrap()),
        Some("ar")
    );
    assert_eq!(
        w(
            fluidized_bed_pressure_drop_u(ex(1.0), ex(0.5), m(1010.0, 0.006), ex(1000.0), ex(9.81))
                .unwrap()
        ),
        Some("rho_particle")
    );
    assert_eq!(
        w(mendelson_bubble_velocity_u(m(2.0, 0.6), ex(1.0), ex(3.0), ex(1.0)).unwrap()),
        Some("diameter")
    );
    // nominal outside the range stays an error
    assert!(bed_height_at_voidage_u(ex(1.0), ex(1.2), ex(0.5)).is_err());
    assert!(wen_yu_voidage_inertial_u(ex(0.05)).is_err());
    // bad std_dev names the input
    let e = morton_number_propagate([3.0, 1.0, 1.0, 1.0, 9.0], [0.0, 0.0, -1.0, 0.0, 0.0], None)
        .unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "mu" });
}

#[test]
fn part2_density_no_slope_morton() {
    let ex = Measured::exact;
    let r = morton_number_u(ex(1000.0), ex(1000.0), ex(1e-3), ex(0.07), ex(9.81)).unwrap();
    assert_eq!(r.value, 0.0);
    assert_eq!(r.std_dev, 0.0);
    assert!(matches!(
        morton_number_u(m(1000.0, 1e-3), ex(1000.0), ex(1e-3), ex(0.07), ex(9.81)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        morton_number_propagate([1000.0, 1000.0, 1e-3, 0.07, 9.81], [0.0; 5], None),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        morton_number_u(m(1001.0, 1e-3), ex(1000.0), ex(1e-3), ex(0.07), ex(9.81)),
        Err(UncertainError::Unavailable(_))
    ));
}

fn mc_std(seed: u64, n: usize, mut f: impl FnMut(&mut u64) -> Option<f64>) -> f64 {
    let mut state = seed;
    let (mut s, mut s2, mut k) = (0.0, 0.0, 0.0);
    for _ in 0..n {
        if let Some(v) = f(&mut state) {
            s += v;
            s2 += v * v;
            k += 1.0;
        }
    }
    ((s2 - s * s / k) / (k - 1.0)).sqrt()
}

#[test]
fn part2_tomiyama_corner_not_below_monte_carlo_and_correlated() {
    let re = 1e4_f64;
    let a = (16.0 / re * (1.0 + 0.15 * re.powf(0.687))).min(48.0 / re);
    let eo = 4.0 * a / (8.0 / 3.0 - a);
    for rel in [0.01, 0.03] {
        let r = bubble_drag_coefficient_tomiyama_clean_u(m(re, rel), m(eo, rel)).unwrap();
        assert!(r.warning.is_some());
        let mc = mc_std(7, 200_000, |st| {
            let (x, y) = (re * (1.0 + rel * normal(st)), eo * (1.0 + rel * normal(st)));
            bubble_drag_coefficient_tomiyama_clean(x, y).ok()
        });
        assert!(r.std_dev >= 0.99 * mc, "{} < {mc}", r.std_dev);
    }
    // linked inputs: the full gradient of one side is used
    let rho = 0.8;
    let c = [[1.0, rho], [rho, 1.0]];
    let (sx, sy) = (0.03 * re, 0.03 * eo);
    let p = bubble_drag_coefficient_tomiyama_clean_propagate([re, eo], [sx, sy], Some(c)).unwrap();
    assert!(p.output.warning.is_some());
    let mc = mc_std(11, 200_000, |st| {
        let (z1, z2) = (normal(st), normal(st));
        let w = rho * z1 + (1.0 - rho * rho).sqrt() * z2;
        bubble_drag_coefficient_tomiyama_clean(re + sx * z1, eo + sy * w).ok()
    });
    assert!(p.output.std_dev >= 0.99 * mc, "{} < {mc}", p.output.std_dev);
    let far = bubble_drag_coefficient_tomiyama_clean_u(m(re, 0.01), m(30.0, 0.01)).unwrap();
    assert!(far.warning.is_none());
}

fn grace_h(d: f64) -> f64 {
    let (rp, rf, mu, s, g) = (1.2_f64, 998.0_f64, 1e-3_f64, 0.072_f64, 9.81_f64);
    let eo = g * (rf - rp) * d * d / s;
    let mo = g * (rf - rp) * mu.powi(4) / (rf * rf * s.powi(3));
    4.0 / 3.0 * eo * mo.powf(-0.149) * (mu / 0.0009).powf(-0.14)
}

#[test]
fn part2_grace_seam_jump_corner_and_monte_carlo() {
    let (mut lo, mut hi) = (1e-3, 1.7e-2);
    for _ in 0..80 {
        let mid = f64::midpoint(lo, hi);
        if grace_h(mid) < 59.3 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let d = f64::midpoint(lo, hi);
    let ex = Measured::exact;
    let call = |rel: f64| {
        grace_terminal_velocity_u(m(d, rel), ex(1.2), ex(998.0), ex(1e-3), ex(0.072), ex(9.81))
    };
    // small uncertainty: the step across the seam exceeds 0.01 u, so the only output is unavailable
    assert!(matches!(call(1e-3), Err(UncertainError::Unavailable(_))));
    // large uncertainty: a corner, with the warning and u + s
    let r = call(0.3).unwrap();
    assert!(r.warning.is_some());
    let mc = mc_std(3, 200_000, |st| {
        grace_terminal_velocity(d * (1.0 + 0.3 * normal(st)), 1.2, 998.0, 1e-3, 0.072, 9.81).ok()
    });
    assert!(r.std_dev >= 0.99 * mc, "{} < {mc}", r.std_dev);
    let far = grace_terminal_velocity_u(
        m(d * 0.5, 0.01),
        ex(1.2),
        ex(998.0),
        ex(1e-3),
        ex(0.072),
        ex(9.81),
    );
    assert!(far.is_ok());
}

#[test]
fn part2_monte_carlo_smooth_functions() {
    let r =
        ergun_minimum_fluidization_reynolds_u(m(1e4, 0.02), m(0.4, 0.02), m(0.8, 0.02)).unwrap();
    let mc = mc_std(5, 200_000, |st| {
        ergun_minimum_fluidization_reynolds(
            1e4 * (1.0 + 0.02 * normal(st)),
            0.4 * (1.0 + 0.02 * normal(st)),
            0.8 * (1.0 + 0.02 * normal(st)),
        )
        .ok()
    });
    assert!((r.std_dev / mc - 1.0).abs() < 0.03, "{} {mc}", r.std_dev);
    let r = wen_yu_voidage_viscous_u(m(0.5, 0.05)).unwrap();
    let mc = mc_std(9, 200_000, |st| {
        wen_yu_voidage_viscous(f64::midpoint(1.0, 0.05 * normal(st))).ok()
    });
    assert!((r.std_dev / mc - 1.0).abs() < 0.03, "{} {mc}", r.std_dev);
}

// ---- Part 3: fluidization fits, hindered settling and non-Newtonian functions ----
use ricemath_fluid_particles::hindered::*;
use ricemath_fluid_particles::non_newtonian::*;

macro_rules! replay3 {
    ($($name:ident: $plain:ident, $u:ident, $prop:ident, $idx:tt;)*) => {$(
        #[test]
        fn $name() {
            replay!($plain, $u, $prop, $idx);
        }
    )*};
}

replay3! {
    part3_replay_saxena_vogel: saxena_vogel_minimum_fluidization_reynolds, saxena_vogel_minimum_fluidization_reynolds_u, saxena_vogel_minimum_fluidization_reynolds_propagate, [0];
    part3_replay_babu: babu_minimum_fluidization_reynolds, babu_minimum_fluidization_reynolds_u, babu_minimum_fluidization_reynolds_propagate, [0];
    part3_replay_thonglimp: thonglimp_minimum_fluidization_reynolds, thonglimp_minimum_fluidization_reynolds_u, thonglimp_minimum_fluidization_reynolds_propagate, [0];
    part3_replay_richardson_zaki: richardson_zaki_exponent, richardson_zaki_exponent_u, richardson_zaki_exponent_propagate, [0, 1];
    part3_replay_garside: garside_al_dibouni_exponent, garside_al_dibouni_exponent_u, garside_al_dibouni_exponent_propagate, [0];
    part3_replay_rowe: rowe_exponent, rowe_exponent_u, rowe_exponent_propagate, [0];
    part3_replay_hindered_settling: hindered_settling_velocity, hindered_settling_velocity_u, hindered_settling_velocity_propagate, [0, 1, 2];
    part3_replay_expanded_bed: expanded_bed_voidage, expanded_bed_voidage_u, expanded_bed_voidage_propagate, [0, 1, 2];
    part3_replay_francis: francis_wall_factor, francis_wall_factor_u, francis_wall_factor_propagate, [0];
    part3_replay_haberman: haberman_sayre_wall_factor, haberman_sayre_wall_factor_u, haberman_sayre_wall_factor_propagate, [0];
    part3_replay_munroe: munroe_wall_factor, munroe_wall_factor_u, munroe_wall_factor_propagate, [0];
    part3_replay_di_felice: di_felice_wall_factor, di_felice_wall_factor_u, di_felice_wall_factor_propagate, [0, 1];
    part3_replay_power_law_reynolds: power_law_particle_reynolds_number, power_law_particle_reynolds_number_u, power_law_particle_reynolds_number_propagate, [0, 1, 2, 3, 4];
    part3_replay_drag_amu: power_law_drag_coefficient_amu, power_law_drag_coefficient_amu_u, power_law_drag_coefficient_amu_propagate, [0, 1];
    part3_replay_drag_kmy: power_law_drag_coefficient_kmy, power_law_drag_coefficient_kmy_u, power_law_drag_coefficient_kmy_propagate, [0, 1];
    part3_replay_terminal_amu: power_law_terminal_velocity_amu, power_law_terminal_velocity_amu_u, power_law_terminal_velocity_amu_propagate, [0, 1, 2, 3, 4, 5];
}

fn p3_warned(r: &Result<Uncertain<f64>, UncertainError>) -> Option<&'static str> {
    r.as_ref().unwrap().warning.map(|w| w.input)
}
fn p3m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
fn p3_unavail(r: &Result<Uncertain<f64>, UncertainError>) -> bool {
    matches!(r, Err(UncertainError::Unavailable(_)))
}

fn p3_mc(mean: f64, sd: f64, state: &mut u64, f: impl Fn(f64) -> f64) -> f64 {
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..30_000 {
        let v = f(mean + sd * normal(state));
        sum += v;
        squares += v * v;
    }
    (squares / 30_000.0 - (sum / 30_000.0).powi(2)).sqrt()
}

#[test]
fn part3_richardson_zaki_corner_has_warning_and_monte_carlo_floor() {
    let mut state = 0x0123_4567_89ab_cdef;
    // At wall_ratio 0 the regimes 200..500 and 0.2..1 meet without a step only at 200.
    let (mean, sd) = (199.8, 0.5);
    let r = richardson_zaki_exponent_u(p3m(mean, sd), Measured::exact(0.0));
    assert_eq!(p3_warned(&r), Some("re"));
    let mc = p3_mc(mean, sd, &mut state, |re| {
        richardson_zaki_exponent(re, 0.0).unwrap()
    });
    assert!(r.unwrap().std_dev >= 0.99 * mc);
    // Linked inputs: the full gradient of one side is used, never a mix.
    let c = [[1.0, 0.7], [0.7, 1.0]];
    let p = richardson_zaki_exponent_propagate([199.8, 0.0], [0.5, 0.001], Some(c)).unwrap();
    assert!(p.output.warning.is_some() && p.output.std_dev > 0.0);
}

#[test]
fn part3_richardson_zaki_jumps_are_unavailable_and_far_points_are_clean() {
    for (re, w) in [(0.2, 0.1), (1.0, 0.1), (500.0, 0.1), (200.0, 0.1)] {
        let r = richardson_zaki_exponent_u(p3m(re, re * 0.01), p3m(w, 0.001));
        assert!(p3_unavail(&r), "re={re}");
        let p = richardson_zaki_exponent_propagate([re, w], [re * 0.01, 0.001], None);
        assert!(matches!(p, Err(UncertainError::Unavailable(_))));
    }
    let far = richardson_zaki_exponent_u(p3m(50.0, 0.5), p3m(0.1, 0.001));
    assert_eq!(p3_warned(&far), None);
    // Exact inputs have no seam to cross.
    let exact = richardson_zaki_exponent_u(Measured::exact(1.0), p3m(0.1, 0.001)).unwrap();
    assert_eq!(exact.warning, None);
    let zero = richardson_zaki_exponent_u(Measured::exact(1.0_f64), Measured::exact(0.1)).unwrap();
    assert_eq!(zero.std_dev.to_bits(), 0);
}

#[test]
fn part3_near_limit_names_each_input_with_a_range() {
    assert_eq!(
        p3_warned(&garside_al_dibouni_exponent_u(p3m(0.01, 0.01))),
        Some("re")
    );
    assert_eq!(p3_warned(&rowe_exponent_u(p3m(0.01, 0.01))), Some("re"));
    assert_eq!(
        p3_warned(&francis_wall_factor_u(p3m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        p3_warned(&haberman_sayre_wall_factor_u(p3m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        p3_warned(&munroe_wall_factor_u(p3m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        p3_warned(&di_felice_wall_factor_u(p3m(5.0, 0.1), p3m(0.99, 0.01))),
        Some("wall_ratio")
    );
    assert_eq!(
        p3_warned(&hindered_settling_velocity_u(
            p3m(1.0, 0.01),
            p3m(0.99, 0.01),
            p3m(3.0, 0.01)
        )),
        Some("voidage")
    );
    assert_eq!(
        p3_warned(&expanded_bed_voidage_u(
            p3m(0.99, 0.01),
            p3m(1.0, 0.0),
            p3m(3.0, 0.01)
        )),
        Some("velocity")
    );
    assert_eq!(
        p3_warned(&power_law_drag_coefficient_amu_u(
            p3m(0.99, 0.01),
            p3m(0.8, 0.001)
        )),
        Some("re")
    );
    assert_eq!(
        p3_warned(&power_law_drag_coefficient_kmy_u(
            p3m(0.5, 0.001),
            p3m(0.11, 0.01)
        )),
        Some("flow_index")
    );
    assert_eq!(
        p3_warned(&power_law_terminal_velocity_amu_u(
            p3m(0.001, 0.0),
            p3m(1000.5, 0.5),
            p3m(1000.0, 0.0),
            p3m(10.0, 0.0),
            p3m(0.8, 0.0),
            p3m(9.81, 0.0)
        )),
        Some("rho_particle")
    );
    // A nominal value outside the range is an error, as in the plain call.
    assert!(matches!(
        garside_al_dibouni_exponent_u(p3m(-1.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        munroe_wall_factor_u(p3m(f64::NAN, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(munroe_wall_factor_u(Measured::new(0.5, -1.0).unwrap_or(Measured::exact(0.5))).is_ok());
}

#[test]
fn part3_no_slope_points() {
    // A power at 0 has an infinite slope: unavailable for an uncertain input and for the
    // full gradient, but the plain value with std_dev 0 when the input is exact.
    assert!(p3_unavail(&garside_al_dibouni_exponent_u(p3m(0.0, 0.1))));
    assert!(garside_al_dibouni_exponent_propagate([0.0_f64], [0.0], None).is_err());
    let exact = garside_al_dibouni_exponent_u(Measured::exact(0.0_f64)).unwrap();
    assert_eq!(exact.std_dev.to_bits(), 0);
    assert_eq!(
        exact.value.to_bits(),
        garside_al_dibouni_exponent(0.0_f64).unwrap().to_bits()
    );
    // |velocity|^(2 - n) with n = 1 is |velocity|: no single slope within 2 sd of 0.
    let near_zero = power_law_particle_reynolds_number_u(
        p3m(0.001, 0.001),
        p3m(0.01, 0.0),
        p3m(1000.0, 0.0),
        p3m(10.0, 0.0),
        p3m(1.0, 0.0),
    );
    assert!(p3_unavail(&near_zero));
    // With n < 1 the slope is 0 at 0, a single value.
    let smooth = power_law_particle_reynolds_number_u(
        p3m(0.0, 0.001),
        p3m(0.01, 0.0),
        p3m(1000.0, 0.0),
        p3m(10.0, 0.0),
        p3m(0.8, 0.0),
    )
    .unwrap();
    assert_eq!(smooth.std_dev.to_bits(), 0);
    // Expanded bed at velocity 0 with n > 1: infinite slope, unavailable.
    assert!(p3_unavail(&expanded_bed_voidage_u(
        p3m(0.0, 0.01),
        p3m(1.0, 0.0),
        p3m(3.0, 0.0)
    )));
    assert!(expanded_bed_voidage_u(Measured::exact(0.0), p3m(1.0, 0.01), p3m(3.0, 0.0)).is_ok());
}

#[test]
fn part3_fixed_seed_monte_carlo_with_correlated_inputs() {
    let mut state = 0x5eed_0003_1234_5678;
    for (mean, sd) in [(5.0, 0.05), (20.0, 0.2)] {
        let r = di_felice_wall_factor_u(p3m(mean, sd), Measured::exact(0.1)).unwrap();
        let mc = p3_mc(mean, sd, &mut state, |re| {
            di_felice_wall_factor(re, 0.1).unwrap()
        });
        close(r.std_dev, mc, 0.02);
    }
    let r = garside_al_dibouni_exponent_u(p3m(10.0, 0.1)).unwrap();
    let mc = p3_mc(10.0, 0.1, &mut state, |re| {
        garside_al_dibouni_exponent(re).unwrap()
    });
    close(r.std_dev, mc, 0.02);
    let r = power_law_drag_coefficient_amu_u(p3m(0.1, 0.001), Measured::exact(0.8)).unwrap();
    let mc = p3_mc(0.1, 0.001, &mut state, |re| {
        power_law_drag_coefficient_amu(re, 0.8).unwrap()
    });
    close(r.std_dev, mc, 0.02);
    // Correlated voidage and exponent: sd of v * e^n.
    let c = [[1.0, 0.0, 0.0], [0.0, 1.0, -0.6], [0.0, -0.6, 1.0]];
    let p =
        hindered_settling_velocity_propagate([1.0, 0.5, 3.0], [0.0, 0.01, 0.05], Some(c)).unwrap();
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..30_000 {
        let (z1, z2) = (normal(&mut state), normal(&mut state));
        let v =
            hindered_settling_velocity(1.0, 0.5 + 0.01 * z1, 3.0 + 0.05 * (-0.6 * z1 + 0.8 * z2))
                .unwrap();
        sum += v;
        squares += v * v;
    }
    let mc = (squares / 30_000.0 - (sum / 30_000.0).powi(2)).sqrt();
    close(p.output.std_dev, mc, 0.03);
}

mod part4 {
    use super::*;
    use ricemath_fluid_particles::{
        non_newtonian::{
            gravity_yield_number, gravity_yield_number_propagate, gravity_yield_number_u,
            power_law_terminal_velocity_kmy, power_law_terminal_velocity_kmy_propagate,
            power_law_terminal_velocity_kmy_u,
        },
        numbers::*,
        packed_bed::*,
        random_bed::*,
        terminal::*,
    };

    macro_rules! replays {
        ($($test:ident: $plain:ident, $u:ident, $prop:ident, $idx:tt;)*) => {$(
            #[test]
            fn $test() {
                replay!($plain, $u, $prop, $idx);
            }
        )*};
    }
    replays! {
        part4_replay_power_law_terminal_velocity_kmy: power_law_terminal_velocity_kmy, power_law_terminal_velocity_kmy_u, power_law_terminal_velocity_kmy_propagate, [0, 1, 2, 3, 4, 5];
        part4_replay_gravity_yield_number: gravity_yield_number, gravity_yield_number_u, gravity_yield_number_propagate, [0, 1, 2, 3, 4];
        part4_replay_particle_reynolds_number: particle_reynolds_number, particle_reynolds_number_u, particle_reynolds_number_propagate, [0, 1, 2, 3];
        part4_replay_packed_bed_reynolds_number: packed_bed_reynolds_number, packed_bed_reynolds_number_u, packed_bed_reynolds_number_propagate, [0, 1, 2, 3, 4];
        part4_replay_archimedes_number: archimedes_number, archimedes_number_u, archimedes_number_propagate, [0, 1, 2, 3, 4];
        part4_replay_dimensionless_diameter: dimensionless_diameter, dimensionless_diameter_u, dimensionless_diameter_propagate, [0, 1, 2, 3, 4];
        part4_replay_dimensionless_velocity: dimensionless_velocity, dimensionless_velocity_u, dimensionless_velocity_propagate, [0, 1, 2, 3, 4];
        part4_replay_stokes_number: stokes_number, stokes_number_u, stokes_number_propagate, [0, 1, 2, 3, 4];
        part4_replay_ferguson_church: ferguson_church_dimensionless_velocity, ferguson_church_dimensionless_velocity_u, ferguson_church_dimensionless_velocity_propagate, [0, 1, 2];
        part4_replay_ergun_pressure_gradient: ergun_pressure_gradient, ergun_pressure_gradient_u, ergun_pressure_gradient_propagate, [0, 1, 2, 3, 4];
        part4_replay_kta_pressure_gradient: kta_pressure_gradient, kta_pressure_gradient_u, kta_pressure_gradient_propagate, [0, 1, 2, 3, 4];
        part4_replay_kozeny_carman: kozeny_carman_pressure_gradient, kozeny_carman_pressure_gradient_u, kozeny_carman_pressure_gradient_propagate, [0, 1, 2, 3, 4];
        part4_replay_ergun_superficial_velocity: ergun_superficial_velocity, ergun_superficial_velocity_u, ergun_superficial_velocity_propagate, [0, 1, 2, 3, 4];
        part4_replay_random_bed_jeschar: random_bed_voidage_jeschar, random_bed_voidage_jeschar_u, random_bed_voidage_jeschar_propagate, [0];
        part4_replay_random_bed_dixon: random_bed_voidage_dixon, random_bed_voidage_dixon_u, random_bed_voidage_dixon_propagate, [0];
        part4_replay_stokes_terminal_velocity: stokes_terminal_velocity, stokes_terminal_velocity_u, stokes_terminal_velocity_propagate, [0, 1, 2, 3, 4];
    }

    fn w(r: Uncertain<f64>) -> Option<&'static str> {
        r.warning.map(|x| x.input)
    }
    macro_rules! unavailable {
        ($e:expr) => {
            matches!($e, Err(UncertainError::Unavailable(_)))
        };
    }

    #[test]
    fn part4_near_limit_warnings_and_nominal_errors() {
        let ex = Measured::exact;
        assert_eq!(
            w(random_bed_voidage_jeschar_u(m(0.49, 0.02)).unwrap()),
            Some("diameter_ratio")
        );
        assert_eq!(w(random_bed_voidage_jeschar_u(m(0.3, 0.01)).unwrap()), None);
        assert_eq!(
            w(random_bed_voidage_dixon_u(m(0.02, 1.0)).unwrap()),
            Some("diameter_ratio")
        );
        assert!(random_bed_voidage_dixon_u(ex(0.6)).is_err());
        assert_eq!(
            w(
                ergun_pressure_gradient_u(ex(0.002), m(0.99, 0.01), ex(0.1), ex(1.2), ex(1.8e-5))
                    .unwrap()
            ),
            Some("voidage")
        );
        assert!(
            ergun_pressure_gradient_u(ex(0.002), ex(1.0), ex(0.1), ex(1.2), ex(1.8e-5)).is_err()
        );
        assert_eq!(
            w(ferguson_church_dimensionless_velocity_u(m(0.1, 0.6), ex(18.0), ex(1.0)).unwrap()),
            Some("d_star")
        );
    }

    #[test]
    fn part4_near_limit_packed_bed_and_terminal() {
        let ex = Measured::exact;
        // kta: voidage and Reynolds limits
        let k = |e: Measured<f64>, v: Measured<f64>| {
            kta_pressure_gradient_u(ex(1.0 / 512.0), e, v, ex(1024.0), ex(1.0 / 1024.0))
        };
        assert_eq!(w(k(m(0.375, 0.02), ex(1e-3)).unwrap()), Some("voidage"));
        assert_eq!(
            w(k(ex(0.375), m(5.0 / 16_384.0 * 1.1, 0.1)).unwrap()),
            Some("velocity")
        );
        assert!(k(ex(0.375), ex(5.0 / 16_384.0 / 2.0)).is_err());
        // kozeny-carman: Reynolds limit 10
        let kc = |v: Measured<f64>| {
            kozeny_carman_pressure_gradient_u(
                ex(1.0 / 512.0),
                ex(0.5),
                v,
                ex(1024.0),
                ex(1.0 / 1024.0),
            )
        };
        assert_eq!(w(kc(m(1.0 / 512.0 * 1.2, 0.05)).unwrap()), Some("velocity"));
        assert!(kc(ex(1.0 / 512.0 * 2.0)).is_err());
        // stokes terminal velocity: Reynolds limit of the law
        assert_eq!(
            w(stokes_terminal_velocity_u(
                m(9.5e-5, 0.1),
                ex(2650.0),
                ex(1000.0),
                ex(1e-3),
                ex(9.81)
            )
            .unwrap()),
            Some("diameter")
        );
        assert!(
            stokes_terminal_velocity_u(ex(1e-3), ex(2650.0), ex(1000.0), ex(1e-3), ex(9.81))
                .is_err()
        );
        assert_eq!(
            w(power_law_terminal_velocity_kmy_u(
                ex(1e-3),
                ex(2500.0),
                ex(1000.0),
                ex(10.0),
                m(0.98, 0.02),
                ex(9.81)
            )
            .unwrap()),
            Some("flow_index")
        );
        // zero standard deviations: std_dev 0 for all inputs
        let r = packed_bed_reynolds_number_u(ex(0.01), ex(2e-3), ex(1000.0), ex(1e-3), ex(0.5))
            .unwrap();
        assert_eq!(r.std_dev.to_bits(), 0);
        assert_eq!(
            archimedes_number_propagate(
                [1e-4, 2650.0, 1000.0, 1e-3, 9.81],
                [0.0, 0.0, 0.0, -1.0, 0.0],
                None
            )
            .unwrap_err(),
            UncertainError::BadStdDev { input: "mu" }
        );
    }

    #[test]
    fn part4_no_slope_at_zero_velocity_and_density_difference() {
        let ex = Measured::exact;
        // |velocity| has no single slope at 0 or within 2 sd of it
        let re = |v: Measured<f64>| particle_reynolds_number_u(v, ex(1e-3), ex(1000.0), ex(1e-3));
        let r = re(ex(0.0)).unwrap();
        assert_eq!((r.value, r.std_dev), (0.0, 0.0));
        assert!(unavailable!(re(Measured::new(0.0, 0.01).unwrap())));
        assert!(unavailable!(re(Measured::new(0.01, 0.01).unwrap())));
        assert!(re(Measured::new(0.05, 0.01).unwrap()).is_ok());
        assert!(unavailable!(particle_reynolds_number_propagate(
            [0.0, 1e-3, 1000.0, 1e-3],
            [0.0; 4],
            None
        )));
        assert!(unavailable!(stokes_number_u(
            m(0.001, 1.0),
            ex(1e-3),
            ex(2650.0),
            ex(1e-3),
            ex(0.01)
        )));
        assert!(unavailable!(packed_bed_reynolds_number_u(
            m(0.001, 1.0),
            ex(1e-3),
            ex(1000.0),
            ex(1e-3),
            ex(0.5)
        )));
    }

    #[test]
    fn part4_no_slope_density_difference() {
        let ex = Measured::exact;
        // a density difference of 0 has no single slope
        assert!(unavailable!(archimedes_number_u(
            ex(1e-3),
            m(1000.0, 1e-3),
            ex(1000.0),
            ex(1e-3),
            ex(9.81)
        )));
        assert!(unavailable!(archimedes_number_u(
            ex(1e-3),
            m(1001.0, 1e-3),
            ex(1000.0),
            ex(1e-3),
            ex(9.81)
        )));
        let z = archimedes_number_u(ex(1e-3), ex(1000.0), ex(1000.0), ex(1e-3), ex(9.81)).unwrap();
        assert_eq!((z.value, z.std_dev), (0.0, 0.0));
        assert!(unavailable!(archimedes_number_propagate(
            [1e-3, 1000.0, 1000.0, 1e-3, 9.81],
            [0.0; 5],
            None
        )));
        assert!(unavailable!(dimensionless_diameter_u(
            ex(1e-3),
            m(1000.0, 1e-3),
            ex(1000.0),
            ex(1e-3),
            ex(9.81)
        )));
        assert!(unavailable!(dimensionless_velocity_u(
            ex(0.1),
            m(1000.5, 1e-3),
            ex(1000.0),
            ex(1e-3),
            ex(9.81)
        )));
        assert!(
            dimensionless_velocity_u(ex(0.1), ex(1000.0), ex(1000.0), ex(1e-3), ex(9.81)).is_err()
        );
        assert!(unavailable!(gravity_yield_number_u(
            ex(5.0),
            ex(0.5),
            m(1001.0, 1e-3),
            ex(1000.0),
            ex(10.0)
        )));
        assert!(unavailable!(stokes_terminal_velocity_u(
            ex(1e-4),
            m(1000.0, 1e-3),
            ex(1000.0),
            ex(1e-3),
            ex(9.81)
        )));
        assert!(
            gravity_yield_number_u(ex(5.0), ex(0.5), ex(1000.0), ex(1000.0), ex(10.0)).is_err()
        );
        // square root at 0 only infinite at the edge: d_star = 0 is finite, slope 0
        let f = ferguson_church_dimensionless_velocity_propagate([0.0, 18.0, 1.0], [0.0; 3], None)
            .unwrap();
        assert_eq!(f.gradient, [0.0; 3]);
        assert_eq!(
            w(ferguson_church_dimensionless_velocity_u(m(0.05, 0.5), ex(18.0), ex(1.0)).unwrap()),
            Some("d_star")
        );
    }

    fn mc(seed: u64, mut f: impl FnMut(&mut u64) -> f64) -> f64 {
        mc_std(seed, 60_000, |s| Some(f(s)))
    }

    #[test]
    fn part4_fixed_seed_monte_carlo_with_correlated_inputs() {
        // ergun pressure gradient, voidage and diameter linked (0.7)
        let x = [0.002, 0.4, 0.1, 1.2, 1.8e-5];
        let rel = 0.01;
        let sd = x.map(|v| v * rel);
        let mut c = [[0.0; 5]; 5];
        for (i, row) in c.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        c[0][1] = 0.7;
        c[1][0] = 0.7;
        let p = ergun_pressure_gradient_propagate(x, sd, Some(c)).unwrap();
        let s = mc(3, |st| {
            let (a, b, z) = (normal(st), normal(st), [normal(st), normal(st), normal(st)]);
            let e = 0.4 * (1.0 + rel * (0.7 * a + (1.0 - 0.49_f64).sqrt() * b));
            ergun_pressure_gradient(
                0.002 * (1.0 + rel * a),
                e,
                0.1 * (1.0 + rel * z[0]),
                1.2 * (1.0 + rel * z[1]),
                1.8e-5 * (1.0 + rel * z[2]),
            )
            .unwrap()
        });
        close(p.output.std_dev, s, 0.03);
    }

    #[test]
    fn part4_fixed_seed_monte_carlo_uncorrelated() {
        // uncorrelated checks
        let r = archimedes_number_u(
            m(1e-4, 0.02),
            m(2650.0, 0.02),
            m(1000.0, 0.02),
            m(1e-3, 0.02),
            m(9.81, 0.02),
        )
        .unwrap();
        let s = mc(5, |st| {
            let mut n = || 1.0 + 0.02 * normal(st);
            archimedes_number(
                1e-4 * n(),
                2650.0 * n(),
                1000.0 * n(),
                1e-3 * n(),
                9.81 * n(),
            )
            .unwrap()
        });
        close(r.std_dev, s, 0.03);
        let r = ergun_superficial_velocity_u(
            m(0.002, 0.01),
            m(0.4, 0.01),
            m(50.0, 0.01),
            m(1.2, 0.01),
            m(1.8e-5, 0.01),
        )
        .unwrap();
        let s = mc(7, |st| {
            let mut n = || 1.0 + 0.01 * normal(st);
            ergun_superficial_velocity(0.002 * n(), 0.4 * n(), 50.0 * n(), 1.2 * n(), 1.8e-5 * n())
                .unwrap()
        });
        close(r.std_dev, s, 0.03);
        let r = kta_pressure_gradient_u(
            m(0.06, 0.01),
            m(0.4, 0.01),
            m(2.0, 0.01),
            m(5.0, 0.01),
            m(3e-5, 0.01),
        )
        .unwrap();
        let s = mc(9, |st| {
            let mut n = || 1.0 + 0.01 * normal(st);
            kta_pressure_gradient(0.06 * n(), 0.4 * n(), 2.0 * n(), 5.0 * n(), 3e-5 * n()).unwrap()
        });
        close(r.std_dev, s, 0.03);
        let r = stokes_terminal_velocity_u(
            m(5e-5, 0.01),
            m(2650.0, 0.01),
            m(1000.0, 0.01),
            m(1e-3, 0.01),
            m(9.81, 0.01),
        )
        .unwrap();
        let s = mc(11, |st| {
            let mut n = || 1.0 + 0.01 * normal(st);
            stokes_terminal_velocity(
                5e-5 * n(),
                2650.0 * n(),
                1000.0 * n(),
                1e-3 * n(),
                9.81 * n(),
            )
            .unwrap()
        });
        close(r.std_dev, s, 0.03);
    }
}

#[path = "uncertain/part5.rs"]
mod part5;
