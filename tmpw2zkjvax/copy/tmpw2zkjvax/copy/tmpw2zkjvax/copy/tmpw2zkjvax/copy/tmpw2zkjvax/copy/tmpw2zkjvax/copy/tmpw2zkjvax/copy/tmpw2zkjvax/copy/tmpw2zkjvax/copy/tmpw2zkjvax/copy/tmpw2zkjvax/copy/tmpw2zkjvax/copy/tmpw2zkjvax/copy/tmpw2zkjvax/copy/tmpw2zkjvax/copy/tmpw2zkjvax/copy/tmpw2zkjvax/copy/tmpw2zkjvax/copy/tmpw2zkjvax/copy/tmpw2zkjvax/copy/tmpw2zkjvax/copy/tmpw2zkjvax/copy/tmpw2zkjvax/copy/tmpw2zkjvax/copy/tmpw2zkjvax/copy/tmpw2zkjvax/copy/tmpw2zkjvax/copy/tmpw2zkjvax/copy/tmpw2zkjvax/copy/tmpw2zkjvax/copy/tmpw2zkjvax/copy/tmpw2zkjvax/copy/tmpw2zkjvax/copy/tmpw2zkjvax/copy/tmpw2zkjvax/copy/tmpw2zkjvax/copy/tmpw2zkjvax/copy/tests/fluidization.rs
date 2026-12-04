//! Minimum-fluidization replay tests (routes O, X and P) and balance properties.

mod common;

use ricemath_fluid_particles::fluidization::{
    chitester_minimum_fluidization_reynolds, ergun_minimum_fluidization_reynolds,
    grace_minimum_fluidization_reynolds, wen_yu_minimum_fluidization_reynolds,
};
use ricemath_fluid_particles::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("ergun_minimum_fluidization_reynolds", |_, a| {
        ergun_minimum_fluidization_reynolds(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (118, 10));
    let r = common::replay::<T, _>("wen_yu_minimum_fluidization_reynolds", |_, a| {
        wen_yu_minimum_fluidization_reynolds(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (15, 3));
    let r = common::replay::<T, _>("chitester_minimum_fluidization_reynolds", |_, a| {
        chitester_minimum_fluidization_reynolds(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (15, 3));
    let r = common::replay::<T, _>("grace_minimum_fluidization_reynolds", |_, a| {
        grace_minimum_fluidization_reynolds(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (15, 3));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn results<T: Float>(ar: T, e: T, p: T) -> [T; 4] {
    [
        ergun_minimum_fluidization_reynolds(ar, e, p).unwrap(),
        wen_yu_minimum_fluidization_reynolds(ar).unwrap(),
        chitester_minimum_fluidization_reynolds(ar).unwrap(),
        grace_minimum_fluidization_reynolds(ar).unwrap(),
    ]
}

/// Given bed properties, when Re is substituted into the Ergun balance, then it gives Ar.
#[test]
fn ergun_balance() {
    let e = 0.45_f64;
    for ar in [1.0, 1e3, 1e6] {
        for p in [1.0, 0.8] {
            let re = ergun_minimum_fluidization_reynolds(ar, e, p).unwrap();
            let balance =
                150.0 * (1.0 - e) / (p * p * e * e * e) * re + 1.75 / (p * e * e * e) * re * re;
            assert!((balance - ar).abs() <= 1e-12 * ar);
        }
    }
}

/// Given small Ar, when each fit is evaluated, then it tends to c2 Ar / (2 c1).
#[test]
fn small_ar_limit() {
    let ar = 1e-6_f64;
    for (actual, c1, c2) in [
        (
            wen_yu_minimum_fluidization_reynolds(ar).unwrap(),
            33.7,
            0.0408,
        ),
        (
            chitester_minimum_fluidization_reynolds(ar).unwrap(),
            28.7,
            0.0494,
        ),
        (
            grace_minimum_fluidization_reynolds(ar).unwrap(),
            27.2,
            0.0408,
        ),
    ] {
        let limit = c2 * ar / (2.0 * c1);
        assert!((actual - limit).abs() <= 1e-9 * limit);
    }
}

/// Given increasing Ar, when the correlations are evaluated, then each Re rises strictly.
#[test]
fn increasing_ar() {
    let mut previous = [0.0_f64; 4];
    for ar in [1e-3, 1.0, 1e3, 1e6, 1e9] {
        let current = results(ar, 0.45, 0.8);
        for (now, before) in current.into_iter().zip(previous) {
            assert!(now > before);
        }
        previous = current;
    }
}

/// Given zero or invalid inputs, when called, then the functions return zero or named errors.
#[test]
fn zero_and_invalid_inputs() {
    for actual in results(0.0_f64, 0.45, 1.0) {
        assert_eq!(actual.to_bits(), 0.0_f64.to_bits());
    }
    for actual in [
        ergun_minimum_fluidization_reynolds(-1.0_f64, 0.45, 1.0),
        wen_yu_minimum_fluidization_reynolds(-1.0),
        chitester_minimum_fluidization_reynolds(-1.0),
        grace_minimum_fluidization_reynolds(-1.0),
    ] {
        assert!(matches!(
            actual,
            Err(Error::InvalidInput { name: "ar", .. })
        ));
    }
    assert!(matches!(
        ergun_minimum_fluidization_reynolds(1.0_f64, 0.45, 1.5),
        Err(Error::InvalidInput {
            name: "sphericity",
            ..
        })
    ));
    // Validation must precede computation even when Ar is zero.
    assert!(matches!(
        ergun_minimum_fluidization_reynolds(0.0_f64, 0.0, 1.5),
        Err(Error::InvalidInput {
            name: "voidage",
            ..
        })
    ));
    assert!(matches!(
        ergun_minimum_fluidization_reynolds(-1.0_f64, f64::NAN, 1.5),
        Err(Error::InvalidInput { name: "ar", .. })
    ));
}

/// Given identical f32 inputs, when evaluated in both types, then results agree within 16 eps.
#[test]
fn f32_agrees_with_f64() {
    let (e, p) = (0.45_f32, 0.8_f32);
    for ar in [1e-3_f32, 10.0, 1e5] {
        let narrow = results(ar, e, p);
        let wide = results(f64::from(ar), f64::from(e), f64::from(p));
        for (a, b) in narrow.into_iter().zip(wide) {
            assert!((f64::from(a) - b).abs() <= 16.0 * f64::from(f32::EPSILON) * b);
        }
    }
}
