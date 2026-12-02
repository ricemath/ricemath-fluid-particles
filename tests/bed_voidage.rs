//! Replay of bed voidage, pressure-drop, and bed expansion values.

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
        _ => unreachable!(),
    }
}

fn replay<T: Float>(file: &str) {
    let text = std::fs::read_to_string(format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let result = call::<T>(f[0], &f[1..=5].iter().filter_map(|v| v.parse::<f64>().ok()).map(T::from_f64).collect::<Vec<_>>());
        if f[1] == "error" {
            assert!(matches!(result, Err(Error::InvalidInput { name: "rho_particle", .. })), "{line}");
        } else {
            let expected: f64 = f[2].parse().unwrap();
            let k: f64 = f[3].parse().unwrap();
            let got = result.unwrap().to_f64();
            assert!((got - expected).abs() <= k * T::EPSILON.to_f64() * expected.abs().max(1.0), "{line}: {got}");
        }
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
        assert!(iv > wen_yu_voidage_inertial((p * 0.9).min(1.0)).unwrap() || p == 1.0);
        assert_eq!(bed_height_at_voidage(1.0, vv, vv), Ok(1.0));
    }
    assert!(matches!(fluidized_bed_pressure_drop(1.0, 0.5, 1000.0, 1000.0, 9.8), Err(Error::InvalidInput { name: "rho_particle", .. })));
}
