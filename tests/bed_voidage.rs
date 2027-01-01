//! Replay of bed voidage, pressure-drop, and bed expansion values.

mod common;
use ricemath_fluid_particles::fluidization::{
    bed_height_at_voidage, fluidized_bed_pressure_drop, wen_yu_voidage_inertial,
    wen_yu_voidage_viscous,
};
use ricemath_fluid_particles::{Error, Float};

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "wen_yu_voidage_inertial" => wen_yu_voidage_inertial(a[0]),
        "wen_yu_voidage_viscous" => wen_yu_voidage_viscous(a[0]),
        "fluidized_bed_pressure_drop" => fluidized_bed_pressure_drop(a[0], a[1], a[2], a[3], a[4]),
        "bed_height_at_voidage" => bed_height_at_voidage(a[0], a[1], a[2]),
        _ => Err(Error::InvalidInput {
            name: "fixture",
            reason: "unknown function",
        }),
    }
}

fn replay<T: Float>(file: &str) {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let text = std::fs::read_to_string(format!("{root}/tests/data/{file}")).unwrap();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let n = match f[0] {
            "wen_yu_voidage_inertial" | "wen_yu_voidage_viscous" => 1,
            "fluidized_bed_pressure_drop" => 5,
            _ => 3,
        };
        let args = f[1..=n]
            .iter()
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect::<Vec<_>>();
        let result = call::<T>(f[0], &args);
        let expected: f64 = f[n + 1].parse().unwrap();
        let k: f64 = f[n + 2].parse().unwrap();
        let got = result.unwrap().to_f64();
        common::replay_value(
            got,
            expected,
            k * T::EPSILON.to_f64() * expected.abs().max(1.0),
            line,
        );
    }
}

#[test]
fn replay_rows_and_properties() {
    replay::<f64>("bed_voidage.tsv");
    replay::<f32>("bed_voidage_f32.tsv");
    for p in [0.2_f64, 0.5, 1.0] {
        let iv = wen_yu_voidage_inertial(p).unwrap();
        let vv = wen_yu_voidage_viscous(p).unwrap();
        assert!(iv < 1.0 && vv < 1.0);
        assert!(
            iv < wen_yu_voidage_inertial((p * 0.9).min(1.0)).unwrap()
                || (p - 1.0).abs() < f64::EPSILON
        );
        assert_eq!(bed_height_at_voidage(1.0, vv, vv), Ok(1.0));
    }
    assert!(matches!(
        fluidized_bed_pressure_drop(1.0, 0.5, 1000.0, 1000.0, 9.8),
        Err(Error::InvalidInput {
            name: "rho_particle",
            ..
        })
    ));
}

#[test]
fn inertial_voidage_rejection_boundary() {
    fn check<T: Float>() {
        let want = Err(Error::OutOfRange {
            name: "sphericity",
            reason: "the inertial fit gives a voidage of 1 or more below a sphericity of about 0.0714",
        });
        assert_eq!(wen_yu_voidage_inertial(T::from_f64(0.01)), want);
        assert_eq!(wen_yu_voidage_inertial(T::from_f64(0.0714)), want);
        let e = wen_yu_voidage_inertial(T::from_f64(0.0715)).unwrap();
        assert!(e < T::ONE && e > T::from_f64(0.99));
    }
    check::<f32>();
    check::<f64>();
}
