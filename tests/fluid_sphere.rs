//! Hadamard-Rybczynski fluid-sphere routes O, X and P.

use ricemath_fluid_particles::drag_shape::{
    hadamard_rybczynski_drag_coefficient as drag, hadamard_rybczynski_factor as factor,
    hadamard_rybczynski_terminal_velocity as terminal,
};
use ricemath_fluid_particles::{Error, Float};

fn replay<T: Float>(data: &str) -> usize {
    data.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields[0] == "hadamard_rybczynski_terminal_velocity" {
                let args = fields[1..7]
                    .iter()
                    .map(|x| T::from_f64(x.parse().unwrap()))
                    .collect::<Vec<_>>();
                let got = terminal(args[0], args[1], args[2], args[3], args[4], args[5])
                    .unwrap()
                    .to_f64();
                let expected = fields[8].parse::<f64>().unwrap();
                let bound = fields[9].parse::<f64>().unwrap();
                assert!(
                    (got - expected).abs() <= bound * T::EPSILON.to_f64() * expected.abs(),
                    "{line}"
                );
                return 1;
            }
            let re = T::from_f64(fields[1].parse().unwrap_or(0.0));
            let kappa = T::from_f64(fields[2].parse().unwrap_or(0.0));
            if fields[0] == "hadamard_rybczynski_factor" {
                let got = factor(re).unwrap().to_f64();
                let expected = fields[5].parse::<f64>().unwrap();
                let bound = fields[6].parse::<f64>().unwrap();
                assert!(
                    (got - expected).abs() <= bound * T::EPSILON.to_f64() * expected.abs(),
                    "{line}"
                );
                return 1;
            }
            if fields[0] == "hadamard_rybczynski_terminal_velocity" {
                let args = fields[1..7]
                    .iter()
                    .map(|x| T::from_f64(x.parse().unwrap()))
                    .collect::<Vec<_>>();
                let got = terminal(args[0], args[1], args[2], args[3], args[4], args[5])
                    .unwrap()
                    .to_f64();
                let expected = fields[8].parse::<f64>().unwrap();
                let bound = fields[9].parse::<f64>().unwrap();
                assert!(
                    (got - expected).abs() <= bound * T::EPSILON.to_f64() * expected.abs(),
                    "{line}"
                );
                return 1;
            }
            let got = if fields[3] == "X" {
                let _factor = factor(kappa).unwrap();
                let rho = T::from_f64(1000.0);
                let mu = T::from_f64(1e-3);
                let d = T::from_f64(0.01);
                let u = re * mu / (rho * d);
                let force = T::from_f64(2.0)
                    * T::from_f64(core::f64::consts::PI)
                    * mu
                    * u
                    * (d / T::TWO)
                    * (T::TWO + T::from_f64(3.0) * kappa)
                    / (T::ONE + kappa);
                Ok(T::from_f64(8.0) * force
                    / (rho * u * u * T::from_f64(core::f64::consts::PI) * d * d))
            } else {
                drag(re, kappa)
            };
            if fields[4] != "-" {
                let name = match got {
                    Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                    Err(Error::OutOfRange { name, .. }) => format!("OutOfRange:{name}"),
                    _ => String::new(),
                };
                assert_eq!(name, fields[4], "{line}");
                1
            } else {
                let expected = fields[5].parse::<f64>().unwrap();
                let bound = fields[6].parse::<f64>().unwrap();
                let actual = got.unwrap().to_f64();
                assert!(
                    (actual - expected).abs() <= bound * T::EPSILON.to_f64() * expected.abs(),
                    "{line}"
                );
                let external = fields[7].parse::<f64>().unwrap();
                assert!(
                    (external - expected).abs() <= 1e-5 * expected.abs(),
                    "{line}"
                );
                1
            }
        })
        .count()
}

/// Given each generated precision file, when replayed, then all oracle, X and error rows pass.
#[test]
fn replay_rows() {
    assert_eq!(replay::<f64>(include_str!("data/fluid_sphere.tsv")), 77);
    assert_eq!(replay::<f32>(include_str!("data/fluid_sphere_f32.tsv")), 77);
}

/// Given valid viscosity ratios, when the factor is evaluated, then its range and limits hold.
#[test]
fn properties() {
    let mut prior = factor(0.0_f64).unwrap();
    assert_eq!(prior, 2.0 / 3.0);
    for kappa in [0.001, 0.1, 0.5, 1.0, 10.0, 1e6] {
        let current = factor(kappa).unwrap();
        assert!(current > prior && current < 1.0);
        prior = current;
    }
    assert_eq!(drag(0.5_f64, 0.0).unwrap(), 32.0);
    assert!(factor(f64::INFINITY).is_err());
}

/// Given terminal inputs, when buoyancy and range boundaries are evaluated, then checks apply.
#[test]
fn terminal_velocity_checks() {
    assert_eq!(terminal(1e-4_f64, 1000.0, 1000.0, 1e-3, 0.0, 9.81), Ok(0.0));
    assert!(matches!(
        terminal(1.0, 3000.0, 1000.0, 1e-3, 0.0, 9.81),
        Err(Error::OutOfRange { name: "re", .. })
    ));
    assert!(matches!(
        terminal(1e-4, 0.0, 1000.0, 1e-3, 0.0, 9.81),
        Err(Error::InvalidInput {
            name: "rho_particle",
            ..
        })
    ));
}
