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
