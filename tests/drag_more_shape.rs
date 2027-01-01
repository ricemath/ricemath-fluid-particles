//! Holzer-Sommerfeld and Tran-Cong drag laws: generated rows (routes O, X) and properties (route P).

mod common;
use ricemath_fluid_particles::drag_shape::{
    HOLZER_SOMMERFELD_RE_MAX, TRAN_CONG_RE_MAX, holzer_sommerfeld_drag_coefficient as holzer,
    tran_cong_drag_coefficient as tran,
};
use ricemath_fluid_particles::{Error, Float};

/// Checks every row of one data file and returns the row count.
fn replay<T: Float>(data: &str) -> usize {
    let rows = data.lines().filter(|line| !line.starts_with('#'));
    rows.map(|line| {
        let fields: Vec<&str> = line.split('\t').collect();
        let arg = |n: usize| T::from_f64(fields[n].parse().unwrap());
        let actual = match fields[0] {
            "holzer_sommerfeld_drag_coefficient" => holzer(arg(1), arg(2), arg(3)),
            "tran_cong_drag_coefficient" => tran(arg(1), arg(2), arg(3)),
            _ => panic!("unknown function: {line}"),
        };
        if fields[4] != "-" {
            let named = match actual {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::OutOfRange { name, .. }) => format!("OutOfRange:{name}"),
                _ => String::new(),
            };
            assert_eq!(named, fields[4], "{line}");
            return;
        }
        let oracle: f64 = fields[5].parse().unwrap();
        let factor: f64 = fields[6].parse().unwrap();
        let actual = actual.unwrap().to_f64();
        common::replay_value(
            actual,
            oracle,
            factor * T::EPSILON.to_f64() * oracle.abs(),
            line,
        );
        let external: f64 = fields[7].parse().unwrap();
        assert!((external - oracle).abs() <= 1e-5 * oracle.abs(), "{line}");
    })
    .count()
}

/// Given the generated rows of both types, when replayed, then each meets its bound or error.
#[test]
fn replay_rows() {
    // 55 + 45 value rows and 29 error rows.
    assert_eq!(replay::<f64>(include_str!("data/drag_more_shape.tsv")), 129);
    assert_eq!(
        replay::<f32>(include_str!("data/drag_more_shape_f32.tsv")),
        129
    );
}

/// Given the range ends, when each law runs there and one step above, then the end passes and
/// the step above is out of range.
#[test]
fn range_ends() {
    assert_eq!(HOLZER_SOMMERFELD_RE_MAX.to_bits(), 3e5_f64.to_bits());
    assert_eq!(TRAN_CONG_RE_MAX.to_bits(), 1500.0_f64.to_bits());
    assert!(holzer(3e5_f64, 0.7, 0.7).is_ok() && tran(1500.0_f64, 1.0, 0.7).is_ok());
    assert!(matches!(
        holzer(3.0001e5_f64, 0.7, 0.7),
        Err(Error::OutOfRange { .. })
    ));
    assert!(matches!(
        tran(1500.1_f64, 1.0, 0.7),
        Err(Error::OutOfRange { .. })
    ));
}

/// Given sphere shape factors and the Stokes limit, when evaluated, then the sphere forms and
/// the fall of Cd with Re below 1e3 hold.
#[test]
fn properties() {
    for re in [1e-3_f64, 1.0, 100.0] {
        let sphere = 24.0 / re + 3.0 / re.sqrt() + 0.42;
        let got = holzer(re, 1.0, 1.0).unwrap();
        assert!((got - sphere).abs() <= 1e-12 * sphere, "{re}");
    }
    for r in [1.0_f64, 1.5, 2.2] {
        let got = tran(1e-6, r, 0.8).unwrap() * 1e-6 / 24.0;
        assert!((got - r).abs() <= 1e-3 * r, "{r}");
    }
    let mut previous = [f64::INFINITY; 2];
    for step in 0..=30 {
        let re = libm::pow(10.0, f64::from(step) / 10.0 - 3.0);
        let now = [holzer(re, 0.7, 0.5).unwrap(), tran(re, 1.2, 0.7).unwrap()];
        assert!(now[0] < previous[0] && now[1] < previous[1], "{re}");
        previous = now;
    }
}
