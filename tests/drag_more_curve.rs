//! Almedeij and Ceylan drag curves: generated rows (routes O, X) and properties (route P).

mod common;
use ricemath_fluid_particles::drag_curve::{
    ALMEDEIJ_RE_MAX, CEYLAN_RE_MAX, CEYLAN_RE_MIN, almedeij_drag_coefficient as almedeij,
    ceylan_drag_coefficient as ceylan,
};
use ricemath_fluid_particles::{Error, Float};

/// Checks every row of one data file and returns the row count.
fn replay<T: Float>(data: &str) -> usize {
    let rows = data.lines().filter(|line| !line.starts_with('#'));
    rows.map(|line| {
        let fields: Vec<&str> = line.split('\t').collect();
        let re = T::from_f64(fields[1].parse().unwrap());
        let actual = match fields[0] {
            "almedeij_drag_coefficient" => almedeij(re),
            "ceylan_drag_coefficient" => ceylan(re),
            _ => panic!("unknown function: {line}"),
        };
        if fields[2] != "-" {
            let named = match actual {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::OutOfRange { name, .. }) => format!("OutOfRange:{name}"),
                _ => String::new(),
            };
            assert_eq!(named, fields[2], "{line}");
            return;
        }
        let oracle: f64 = fields[3].parse().unwrap();
        let factor: f64 = fields[4].parse().unwrap();
        let actual = actual.unwrap().to_f64();
        let bound = factor * T::EPSILON.to_f64() * oracle.abs();
        common::replay_value(actual, oracle, bound, line);
        if fields[5] != "-" {
            let external: f64 = fields[5].parse().unwrap();
            assert!((external - oracle).abs() <= 1e-6 * oracle.abs(), "{line}");
        }
    })
    .count()
}

/// Given the generated rows of both types, when replayed, then each meets its bound or error.
#[test]
fn replay_rows() {
    // 16 values and 5 errors (Almedeij); 9 values and 6 errors (Ceylan).
    assert_eq!(replay::<f64>(include_str!("data/drag_more_curve.tsv")), 36);
    let single = include_str!("data/drag_more_curve_f32.tsv");
    assert_eq!(replay::<f32>(single), 36);
}

/// Given the two curves, when evaluated, then the range ends, the Stokes limit, the agreement
/// of `f32` with `f64` and the fall with `Re` hold.
#[test]
fn properties() {
    let ends = [ALMEDEIJ_RE_MAX, CEYLAN_RE_MIN, CEYLAN_RE_MAX];
    assert_eq!(ends.map(f64::to_bits), [1e6, 0.1, 1e6].map(f64::to_bits));
    assert!(ceylan(0.1_f32).is_ok() && ceylan(1e6_f32).is_ok() && almedeij(1e6_f32).is_ok());
    assert!((almedeij(1e-6_f64).unwrap() * 1e-6 / 24.0 - 1.0).abs() <= 1e-3);
    for re in [1.0_f32, 100.0] {
        let single = almedeij(re).unwrap();
        let double = almedeij(f64::from(re)).unwrap();
        assert!(single.is_finite() && (f64::from(single) - double).abs() <= 1e-5 * double);
    }
    let mut previous = [f64::INFINITY; 2];
    for step in 0..=40 {
        let re = libm::pow(10.0, f64::from(step) / 10.0 - 1.0).max(CEYLAN_RE_MIN);
        let now = [almedeij(re).unwrap(), ceylan(re).unwrap()];
        assert!(now[0] < previous[0] && now[1] < previous[1], "{re}");
        previous = now;
    }
}
