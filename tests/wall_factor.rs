//! Wall factors: independent oracle replay and physical limit properties.

mod common;
use ricemath_fluid_particles::hindered::{
    di_felice_wall_factor, francis_wall_factor, haberman_sayre_wall_factor, munroe_wall_factor,
};
use ricemath_fluid_particles::{Error, Float};

const NAMES: [&str; 4] = [
    "francis_wall_factor",
    "haberman_sayre_wall_factor",
    "munroe_wall_factor",
    "di_felice_wall_factor",
];

fn replay<T: Float>(data: &str) {
    let evaluate = |name: &str, re: T, wall: T| match name {
        "francis_wall_factor" => francis_wall_factor(wall),
        "haberman_sayre_wall_factor" => haberman_sayre_wall_factor(wall),
        "munroe_wall_factor" => munroe_wall_factor(wall),
        "di_felice_wall_factor" => di_felice_wall_factor(re, wall),
        _ => panic!("unknown fixture function {name}"),
    };
    let mut counts = [0; 4];
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let fields: [&str; 7] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let [name, re, wall, error, oracle, factor, external] = fields;
        counts[NAMES
            .iter()
            .position(|candidate| *candidate == name)
            .unwrap()] += 1;
        let actual = evaluate(
            name,
            T::from_f64(re.parse().unwrap()),
            T::from_f64(wall.parse().unwrap()),
        );
        if error != "-" {
            let expected = error.strip_prefix("InvalidInput:").unwrap();
            assert!(
                matches!(actual, Err(Error::InvalidInput { name, .. }) if name == expected),
                "{line}: {actual:?}"
            );
            continue;
        }
        let oracle: f64 = oracle.parse().unwrap();
        let factor: f64 = factor.parse().unwrap();
        let actual = actual.unwrap().to_f64();
        common::replay_value(
            actual,
            oracle,
            factor * T::EPSILON.to_f64() * oracle.abs(),
            line,
        );
        let external: f64 = external.parse().unwrap();
        assert!((external - oracle).abs() <= 1e-9 * oracle.abs(), "{line}");
    }
    assert_eq!(counts, [17, 17, 17, 51]);
}

fn properties<T: Float>() {
    let evaluate = |name: &str, re: T, wall: T| match name {
        "francis_wall_factor" => francis_wall_factor(wall),
        "haberman_sayre_wall_factor" => haberman_sayre_wall_factor(wall),
        "munroe_wall_factor" => munroe_wall_factor(wall),
        "di_felice_wall_factor" => di_felice_wall_factor(re, wall),
        _ => panic!("unknown fixture function {name}"),
    };
    for name in NAMES {
        for re in [0.0, 0.1, 1.0, 1e5, T::MAX.to_f64()] {
            assert_eq!(evaluate(name, T::from_f64(re), T::ZERO), Ok(T::ONE));
            let mut previous = T::ONE;
            for wall in [
                1e-4,
                0.01,
                0.05,
                0.1,
                0.3,
                0.5,
                0.9,
                1.0 - 2.0_f64.powi(-20),
            ] {
                let now = evaluate(name, T::from_f64(re), T::from_f64(wall)).unwrap();
                assert!(now > T::ZERO && now < previous, "{name}: {re}, {wall}");
                previous = now;
            }
        }
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 1.0] {
            assert!(matches!(
                evaluate(name, T::ZERO, T::from_f64(bad)),
                Err(Error::InvalidInput {
                    name: "wall_ratio",
                    ..
                })
            ));
        }
    }
    let wall = T::from_f64(0.5);
    let base = (T::ONE - wall) / (T::ONE - T::from_f64(0.33) * wall);
    for (re, exponent) in [(T::ZERO, 3.3), (T::MAX, 0.85)] {
        let actual = di_felice_wall_factor(re, wall).unwrap().to_f64();
        let limit = base.powf(T::from_f64(exponent)).to_f64();
        assert!((actual - limit).abs() <= 16.0 * T::EPSILON.to_f64() * limit);
    }
    let francis = francis_wall_factor(T::from_f64(0.05)).unwrap().to_f64();
    let haberman = haberman_sayre_wall_factor(T::from_f64(0.05))
        .unwrap()
        .to_f64();
    assert!((francis - haberman).abs() <= 0.02 * haberman);
    assert!(matches!(
        di_felice_wall_factor(T::from_f64(f64::NAN), T::ONE),
        Err(Error::InvalidInput { name: "re", .. })
    ));
}

/// Given both generated data files and valid input limits, when evaluated, then O, X and P hold.
#[test]
fn oracle_rows_and_physical_properties() {
    replay::<f64>(include_str!("data/wall_factor.tsv"));
    replay::<f32>(include_str!("data/wall_factor_f32.tsv"));
    properties::<f64>();
    properties::<f32>();
}
