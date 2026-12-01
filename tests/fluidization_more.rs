//! Additional minimum-fluidization fits: independent replay and limit properties.

use ricemath_fluid_particles::fluidization::{
    babu_minimum_fluidization_reynolds, richardson_minimum_fluidization_reynolds,
    saxena_vogel_minimum_fluidization_reynolds, thonglimp_minimum_fluidization_reynolds,
};
use ricemath_fluid_particles::{Error, Float};

fn evaluate<T: Float>(name: &str, ar: T) -> Result<T, Error> {
    match name {
        "richardson_minimum_fluidization_reynolds" => richardson_minimum_fluidization_reynolds(ar),
        "saxena_vogel_minimum_fluidization_reynolds" => {
            saxena_vogel_minimum_fluidization_reynolds(ar)
        }
        "babu_minimum_fluidization_reynolds" => babu_minimum_fluidization_reynolds(ar),
        "thonglimp_minimum_fluidization_reynolds" => thonglimp_minimum_fluidization_reynolds(ar),
        _ => Err(Error::InvalidInput {
            name: "fixture",
            reason: "unknown function",
        }),
    }
}

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 4];
    let names = ["richardson", "saxena_vogel", "babu", "thonglimp"];
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let fields: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let [name, ar, error, oracle, factor, external] = fields;
        let ar = T::from_f64(ar.parse().unwrap());
        let actual = evaluate(name, ar);
        for (count, prefix) in counts.iter_mut().zip(names) {
            if name == format!("{prefix}_minimum_fluidization_reynolds") {
                *count += 1;
            }
        }
        if error != "-" {
            assert_eq!(error, "InvalidInput:ar");
            assert!(
                matches!(actual, Err(Error::InvalidInput { name: "ar", .. })),
                "{line}"
            );
            continue;
        }
        let oracle: f64 = oracle.parse().unwrap();
        let factor: f64 = factor.parse().unwrap();
        let actual = actual.unwrap().to_f64();
        if oracle == 0.0 {
            assert_eq!(actual, 0.0);
        } else {
            assert!(
                (actual - oracle).abs() <= factor * T::EPSILON.to_f64() * oracle.abs(),
                "{line}: {actual}"
            );
        }
        if external != "-" {
            let external: f64 = external.parse().unwrap();
            assert!((external - oracle).abs() <= 1e-6 * oracle.abs(), "{line}");
        }
    }
    assert_eq!(counts, [12; 4]);
}

/// Given generated rows, when evaluated in f64, then all bounds and named errors pass.
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/fluidization_more.tsv"));
}

/// Given generated rows at rounded inputs, when evaluated in f32, then all bounds pass.
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/fluidization_more_f32.tsv"));
}

fn properties<T: Float>() {
    for (name, c1, c2) in [
        ("richardson", 25.7, 0.0365),
        ("saxena_vogel", 25.28, 0.0571),
        ("babu", 25.25, 0.0651),
        ("thonglimp", 31.6, 0.0425),
    ] {
        let name = format!("{name}_minimum_fluidization_reynolds");
        let mut previous = T::ZERO;
        for ar in [1e-6, 1e-3, 1.0, 1e2, 1e4, 1e6, 1e8, 1e10] {
            let now = evaluate(&name, T::from_f64(ar)).unwrap();
            assert!(now > previous, "{name}: {ar}");
            previous = now;
        }
        let small = evaluate(&name, T::from_f64(1e-6)).unwrap().to_f64();
        let limit = c2 * 1e-6 / (2.0 * c1);
        let tolerance = (8.0 * T::EPSILON.to_f64()).max(1e-9);
        assert!((small - limit).abs() <= tolerance * limit);
        let large = evaluate(&name, T::from_f64(1e10)).unwrap().to_f64();
        let limit = libm::sqrt(c2 * 1e10) - c1;
        assert!((large - limit).abs() <= 1e-3 * limit);
        for ar in [T::MAX, T::MIN_POSITIVE] {
            assert!(evaluate(&name, ar).unwrap().is_finite());
        }
        assert!(matches!(
            evaluate(&name, T::from_f64(f64::NEG_INFINITY)),
            Err(Error::InvalidInput { name: "ar", .. })
        ));
    }
}

/// Given increasing and limiting Ar, when each fit runs, then it rises and meets its limits.
#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
