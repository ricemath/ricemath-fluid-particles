//! Independent data replay and properties of the Almedeij and Ceylan sphere fits.
use ricemath_fluid_particles::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut rows = 0;
    let mut external = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, input, error, oracle, bound, cross] = fields.as_slice() else {
            assert!(false, "invalid data row: {line}");
            return;
        };
        let re = T::from_f64(input.parse().unwrap());
        let actual = match *name {
            "almedeij_drag_coefficient" => almedeij_drag_coefficient(re),
            "ceylan_drag_coefficient" => ceylan_drag_coefficient(re),
            _ => {
                assert!(false, "unknown function: {name}");
                return;
            }
        };
        match *error {
            "InvalidInput:re" => assert!(matches!(
                actual,
                Err(Error::InvalidInput { name: "re", .. })
            )),
            "OutOfRange:re" => assert!(matches!(actual, Err(Error::OutOfRange { name: "re", .. }))),
            "-" => {
                let o: f64 = oracle.parse().unwrap();
                let k: f64 = bound.parse().unwrap();
                let y = actual.unwrap().to_f64();
                assert!(
                    (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
                    "{line}: {y}"
                );
                if *cross != "-" {
                    let x: f64 = cross.parse().unwrap();
                    assert!((x - o).abs() <= 1e-6 * o.abs());
                    external += 1;
                }
            }
            _ => {
                assert!(false, "unknown error: {error}");
                return;
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 39);
    assert!(external > 10);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/drag_more_curve.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/drag_more_curve_f32.tsv"));
}
use ricemath_fluid_particles::drag_curve::{almedeij_drag_coefficient, ceylan_drag_coefficient};

#[test]
fn finite_f32_and_properties() {
    for re in [1.0_f32, 100.0] {
        let a = almedeij_drag_coefficient(re).unwrap();
        let b = almedeij_drag_coefficient(f64::from(re)).unwrap();
        assert!(a.is_finite());
        assert!((f64::from(a) / b - 1.0).abs() < 1e-5);
    }
    assert!((almedeij_drag_coefficient(1e-6_f64).unwrap() * 1e-6 / 24.0 - 1.0).abs() < 1e-3);
    for f in [almedeij_drag_coefficient::<f64>, ceylan_drag_coefficient] {
        let mut last = f64::MAX;
        for re in [0.1, 1.0, 10.0, 100.0, 1000.0] {
            let cd = f(re).unwrap();
            assert!(cd < last);
            last = cd;
        }
    }
}
