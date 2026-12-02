//! Hadamard-Rybczynski fluid-sphere routes O, X and P.

use ricemath_fluid_particles::drag_shape::{
    hadamard_rybczynski_drag_coefficient as drag, hadamard_rybczynski_factor as factor,
    hadamard_rybczynski_terminal_velocity as terminal,
};
use ricemath_fluid_particles::{Error, Float};

fn assert_within<T: Float>(actual: T, expected: f64, bound: f64, line: &str) {
    let error = (actual.to_f64() - expected).abs();
    assert!(
        error <= bound * T::EPSILON.to_f64() * expected.abs(),
        "{line}"
    );
}

fn check_terminal<T: Float>(fields: &[&str], line: &str) {
    let d = T::from_f64(fields[1].parse().unwrap());
    let rp = T::from_f64(fields[2].parse().unwrap());
    let rf = T::from_f64(fields[3].parse().unwrap());
    let mu = T::from_f64(fields[4].parse().unwrap());
    let mup = T::from_f64(fields[5].parse().unwrap());
    let g = T::from_f64(fields[6].parse().unwrap());
    let got = terminal(d, rp, rf, mu, mup, g).unwrap();
    let expected = fields[7].parse::<f64>().unwrap();
    let error = (got.to_f64() - expected).abs();
    let density_rounding_scale = expected.abs() * (rp.to_f64().abs() + rf.to_f64().abs())
        / (rp.to_f64() - rf.to_f64()).abs();
    assert!(
        error
            <= fields[8].parse::<f64>().unwrap()
                * T::EPSILON.to_f64()
                * (expected.abs() + density_rounding_scale),
        "{line}"
    );
}

fn check_drag<T: Float>(fields: &[&str], line: &str) {
    let re = T::from_f64(fields[1].parse().unwrap_or(0.0));
    let kappa = T::from_f64(fields[2].parse().unwrap_or(0.0));
    if fields[0] == "hadamard_rybczynski_factor" {
        assert_within::<T>(
            factor(re).unwrap(),
            fields[5].parse().unwrap(),
            fields[6].parse().unwrap(),
            line,
        );
        return;
    }
    let got = if fields[3] == "X" {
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
        Ok(T::from_f64(8.0) * force / (rho * u * u * T::from_f64(core::f64::consts::PI) * d * d))
    } else {
        drag(re, kappa)
    };
    if fields[4] == "-" {
        let actual = got.unwrap();
        assert_within::<T>(
            actual,
            fields[5].parse().unwrap(),
            fields[6].parse().unwrap(),
            line,
        );
        let expected = fields[5].parse::<f64>().unwrap();
        assert!(
            (fields[7].parse::<f64>().unwrap() - expected).abs() <= 1e-5 * expected.abs(),
            "{line}"
        );
    } else {
        let name = match got {
            Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
            Err(Error::OutOfRange { name, .. }) => format!("OutOfRange:{name}"),
            _ => String::new(),
        };
        assert_eq!(name, fields[4], "{line}");
    }
}

fn replay<T: Float>(data: &str) -> usize {
    data.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields[0] == "hadamard_rybczynski_terminal_velocity" {
                check_terminal::<T>(&fields, line);
            } else {
                check_drag::<T>(&fields, line);
            }
            1
        })
        .sum()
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
        Err(Error::OutOfRange {
            name: "diameter",
            ..
        })
    ));
    assert!(matches!(
        terminal(1e-4, 0.0, 1000.0, 1e-3, 0.0, 9.81),
        Err(Error::InvalidInput {
            name: "rho_particle",
            ..
        })
    ));
}
