//! Generated O/X replay and route P checks for settling numbers.
use ricemath_fluid_particles::numbers::{
    FERGUSON_CHURCH_C1, FERGUSON_CHURCH_C2_ANGULAR, FERGUSON_CHURCH_C2_NATURAL,
    FERGUSON_CHURCH_C2_SMOOTH, archimedes_number, dimensionless_diameter, dimensionless_velocity,
    ferguson_church_dimensionless_velocity, stokes_number,
};
use ricemath_fluid_particles::{Error, Float};
macro_rules! replay {
    ($float:ty, $data:expr) => {{
            type T = $float;
            let data: &str = $data;
            let c = T::from_f64;
            for d in [1e-7, 1e-5, 1e-3, 0.1] {
                let ds = dimensionless_diameter(c(d), c(2650.0), c(1000.0), c(1e-3), c(9.81)).unwrap();
                let ar = archimedes_number(c(d), c(2650.0), c(1000.0), c(1e-3), c(9.81)).unwrap();
                assert!((ds * ds * ds - ar).abs() <= c(8.0) * T::EPSILON * ar);
            }
            for c2 in [
                FERGUSON_CHURCH_C2_SMOOTH,
                FERGUSON_CHURCH_C2_NATURAL,
                FERGUSON_CHURCH_C2_ANGULAR,
            ] {
                for (ds, limit) in [
                    (1e-3, 1e-6 / FERGUSON_CHURCH_C1),
                    (1e4, (1e4 / (0.75 * c2)).sqrt()),
                ] {
                    let w = ferguson_church_dimensionless_velocity(c(ds), c(FERGUSON_CHURCH_C1), c(c2))
                        .unwrap();
                    assert!((w.to_f64() / limit - 1.0).abs() < 0.01);
                }
            }

            for line in data
                .lines()
                .filter(|s| !s.starts_with('#') && !s.is_empty())
            {
                let fields: Vec<_> = line.split('\t').collect();
                let [name, a, b, c, d, e, error, oracle, factor, external] = fields[..] else {
                    panic!("invalid row {line}");
                };
                let [a, b, c, d, e] = [a, b, c, d, e].map(|s| T::from_f64(s.parse().unwrap()));
                let result = match name {
                    "dimensionless_diameter" => dimensionless_diameter(a, b, c, d, e),
                    "dimensionless_velocity" => dimensionless_velocity(a, b, c, d, e),
                    "stokes_number" => stokes_number(a, b, c, d, e),
                    "ferguson_church_dimensionless_velocity" => {
                        ferguson_church_dimensionless_velocity(a, b, c)
                    }
                    _ => panic!("unknown function {name}"),
                };
                if error == "-" {
                    let o: f64 = oracle.parse().unwrap();
                    let k: f64 = factor.parse().unwrap();
                    let x: f64 = external.parse().unwrap();
                    let y = result.unwrap().to_f64();
                    assert!(
                        (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
                        "{line}: {y}"
                    );
                    assert!((x - o).abs() <= 1e-6 * o.abs(), "{line}: X={x}");
                } else if error == "NoValue" {
                    assert!(
                        matches!(result, Err(Error::NoValue { .. })),
                        "{line}: {result:?}"
                    );
                } else {
                    assert!(
                        matches!(result, Err(Error::InvalidInput { name, .. }) if name == error),
                        "{line}: {result:?}"
                    );
                }
            }
    }};
}
// Given generated data, when both types run, then every O/X bound and named error holds.
#[test]
fn replay_rows() {
    replay!(f64, include_str!("data/settling_numbers.tsv"));
    replay!(f32, include_str!("data/settling_numbers_f32.tsv"));
}
// Given valid inputs, when the definitions run, then Ar=d*^3 and both settling limits hold.
#[test]
fn route_p() {
    replay!(f64, "");
    replay!(f32, "");
}
