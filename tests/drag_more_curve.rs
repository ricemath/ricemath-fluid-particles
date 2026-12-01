//! The drag curves of Almedeij and Ceylan: replay of the generated rows (routes O and X) and
//! properties (route P).

use ricemath_fluid_particles::drag_curve::{
    ALMEDEIJ_RE_MAX, CEYLAN_RE_MAX, CEYLAN_RE_MIN, almedeij_drag_coefficient,
    ceylan_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

fn evaluate<T: Float>(name: &str, re: T) -> Result<T, Error> {
    match name {
        "almedeij_drag_coefficient" => almedeij_drag_coefficient(re),
        "ceylan_drag_coefficient" => ceylan_drag_coefficient(re),
        _ => Err(Error::NoValue {
            reason: "unknown function in the data file",
        }),
    }
}

/// Checks every row of one data file and returns the row count of each function.
fn replay<T: Float>(data: &str) -> [usize; 2] {
    let mut counts = [0; 2];
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let fields: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let [name, re, error, oracle, factor, external] = fields;
        counts[usize::from(name == "ceylan_drag_coefficient")] += 1;
        let actual = evaluate(name, T::from_f64(re.parse().unwrap()));
        match error {
            "-" => {}
            "InvalidInput:re" => {
                assert!(
                    matches!(actual, Err(Error::InvalidInput { name: "re", .. })),
                    "{line}"
                );
                continue;
            }
            "OutOfRange:re" => {
                assert!(
                    matches!(actual, Err(Error::OutOfRange { name: "re", .. })),
                    "{line}"
                );
                continue;
            }
            _ => panic!("unknown error column: {line}"),
        }
        let oracle: f64 = oracle.parse().unwrap();
        let factor: f64 = factor.parse().unwrap();
        let actual = actual.unwrap().to_f64();
        assert!(
            (actual - oracle).abs() <= factor * T::EPSILON.to_f64() * oracle.abs(),
            "{line}: {actual}"
        );
        if external != "-" {
            let external: f64 = external.parse().unwrap();
            assert!((external - oracle).abs() <= 1e-6 * oracle.abs(), "{line}");
        }
    }
    counts
}

/// Given the generated rows of both types, when they are replayed, then each passes its bound
/// or gives its named error.
#[test]
fn replay_rows() {
    // 16 values and 5 errors (Almedeij); 9 values and 6 errors (Ceylan).
    assert_eq!(
        replay::<f64>(include_str!("data/drag_more_curve.tsv")),
        [21, 15]
    );
    assert_eq!(
        replay::<f32>(include_str!("data/drag_more_curve_f32.tsv")),
        [21, 15]
    );
}

/// Given the stated ranges, when the constants are read, then they are the ends of the spec.
#[test]
fn range_ends() {
    assert_eq!(ALMEDEIJ_RE_MAX.to_bits(), 1e6_f64.to_bits());
    assert_eq!(CEYLAN_RE_MIN.to_bits(), 0.1_f64.to_bits());
    assert_eq!(CEYLAN_RE_MAX.to_bits(), 1e6_f64.to_bits());
    assert!(ceylan_drag_coefficient(0.1_f32).is_ok());
    assert!(ceylan_drag_coefficient(1e6_f32).is_ok());
    assert!(almedeij_drag_coefficient(1e6_f32).is_ok());
}

/// Given a very small Re, when Almedeij is evaluated, then Cd is near the law of Stokes.
#[test]
fn almedeij_stokes_limit() {
    let cd = almedeij_drag_coefficient(1e-6_f64).unwrap();
    assert!((cd * 1e-6 / 24.0 - 1.0).abs() <= 1e-3);
}

/// Given Re = 1 and 100, when Almedeij runs in f32, then it is finite and agrees with f64.
#[test]
fn almedeij_f32_agrees_with_f64() {
    for re in [1.0_f32, 100.0] {
        let single = almedeij_drag_coefficient(re).unwrap();
        let double = almedeij_drag_coefficient(f64::from(re)).unwrap();
        assert!(single.is_finite());
        assert!((f64::from(single) - double).abs() <= 1e-5 * double);
    }
}

/// Given rising Re from 0.1 to 1e3, when either curve is evaluated, then Cd falls.
#[test]
fn both_curves_fall() {
    for name in ["almedeij_drag_coefficient", "ceylan_drag_coefficient"] {
        let mut previous = f64::INFINITY;
        for step in 0..=40 {
            let re = libm::pow(10.0, f64::from(step) / 10.0 - 1.0).max(CEYLAN_RE_MIN);
            let now = evaluate(name, re).unwrap();
            assert!(now < previous, "{name}: {re}");
            previous = now;
        }
    }
}
