//! Fixture replay and route P tests of hindered settling and bed expansion.

mod common;

use ricemath_fluid_particles::hindered::{
    expanded_bed_voidage, garside_al_dibouni_exponent, hindered_settling_velocity,
    richardson_zaki_exponent, rowe_exponent,
};
use ricemath_fluid_particles::{Error, Float};

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 5] {
    [
        counts(common::replay::<T, _>(
            "richardson_zaki_exponent",
            |_, a| richardson_zaki_exponent(a[0], a[1]),
        )),
        counts(common::replay::<T, _>(
            "garside_al_dibouni_exponent",
            |_, a| garside_al_dibouni_exponent(a[0]),
        )),
        counts(common::replay::<T, _>("rowe_exponent", |_, a| {
            rowe_exponent(a[0])
        })),
        counts(common::replay::<T, _>(
            "hindered_settling_velocity",
            |_, a| hindered_settling_velocity(a[0], a[1], a[2]),
        )),
        counts(common::replay::<T, _>("expanded_bed_voidage", |_, a| {
            expanded_bed_voidage(a[0], a[1], a[2])
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(57, 6), (13, 3), (13, 3), (49, 9), (39, 15)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(57, 6), (13, 3), (13, 3), (49, 9), (39, 15)]
    );
}

#[test]
fn exponent_bounds_and_limits() {
    let mut previous_g = 5.1_f64;
    let mut previous_r = 4.7_f64;
    for re in [0.0_f64, 0.1, 0.5, 10.0, 1e3, 1e6] {
        for wall_ratio in [0.0, 0.05] {
            let n = richardson_zaki_exponent(re, wall_ratio).unwrap();
            assert!((2.39..=4.65 + 19.5 * wall_ratio).contains(&n));
        }
        let g = garside_al_dibouni_exponent(re).unwrap();
        let r = rowe_exponent(re).unwrap();
        assert!(g > 2.7 && g <= 5.1 && g <= previous_g);
        assert!(r > 2.34 && r <= 4.7 && r <= previous_r);
        previous_g = g;
        previous_r = r;
    }
    assert_eq!(garside_al_dibouni_exponent(0.0_f64), Ok(5.1));
    assert_eq!(rowe_exponent(0.0_f64), Ok(4.7));
}

#[test]
fn velocity_voidage_round_trip() {
    for e in [0.4_f64, 0.6, 0.9] {
        for n in [2.39, 4.65] {
            let velocity = hindered_settling_velocity(0.01, e, n).unwrap();
            let recovered = expanded_bed_voidage(velocity, 0.01, n).unwrap();
            assert!((recovered - e).abs() <= 1e-13 * e);
        }
    }
}

#[test]
fn velocity_sign_and_domain_errors() {
    let positive = hindered_settling_velocity(0.02_f64, 0.5, 3.0).unwrap();
    let negative = hindered_settling_velocity(-0.02_f64, 0.5, 3.0).unwrap();
    assert_eq!(negative.to_bits(), (-positive).to_bits());
    assert!(matches!(
        expanded_bed_voidage(0.02_f64, 0.01, 3.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        richardson_zaki_exponent(1.0_f64, 1.0),
        Err(Error::InvalidInput {
            name: "wall_ratio",
            ..
        })
    ));
    assert!(matches!(
        hindered_settling_velocity(0.01_f64, 0.0, 3.0),
        Err(Error::InvalidInput {
            name: "voidage",
            ..
        })
    ));
}

#[test]
fn endpoint_values_and_input_order() {
    assert_eq!(hindered_settling_velocity(-0.02_f64, 1.0, 0.0), Ok(-0.02));
    assert_eq!(expanded_bed_voidage(0.0_f64, 0.01, 3.0), Ok(0.0));
    assert_eq!(expanded_bed_voidage(0.01_f64, 0.01, 3.0), Ok(1.0));
    assert!(matches!(
        richardson_zaki_exponent(-1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "re", .. })
    ));
    assert!(matches!(
        hindered_settling_velocity(f64::NAN, 0.0, -1.0),
        Err(Error::InvalidInput {
            name: "v_terminal",
            ..
        })
    ));
    assert!(matches!(
        expanded_bed_voidage(-1.0_f64, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "velocity",
            ..
        })
    ));
    assert!(matches!(
        expanded_bed_voidage(0.02_f64, 0.01, 0.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}
