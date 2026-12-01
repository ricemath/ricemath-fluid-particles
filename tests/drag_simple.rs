//! Replay and route P checks for the four explicit sphere drag fits.
mod common;

use ricemath_fluid_particles::drag_simple::{
    CHENG_RE_MAX, KHAN_RICHARDSON_RE_MAX, ROUSE_RE_MAX, SWAMEE_OJHA_RE_MAX, cheng_drag_coefficient,
    khan_richardson_drag_coefficient, rouse_drag_coefficient, swamee_ojha_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

fn replay<T: Float>(error_rows: usize) {
    let r = common::replay::<T, _>("cheng_drag_coefficient", |_, a| {
        cheng_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (33, error_rows));
    let r = common::replay::<T, _>("khan_richardson_drag_coefficient", |_, a| {
        khan_richardson_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (31, error_rows));
    let r = common::replay::<T, _>("swamee_ojha_drag_coefficient", |_, a| {
        swamee_ojha_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (32, error_rows));
    let r = common::replay::<T, _>("rouse_drag_coefficient", |_, a| {
        rouse_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (33, error_rows));
}

#[test]
fn replay_f64() {
    replay::<f64>(6);
}

#[test]
fn replay_f32() {
    replay::<f32>(7);
}

fn fits<T: Float>() -> [common::DragFn<T>; 4] {
    [
        cheng_drag_coefficient,
        khan_richardson_drag_coefficient,
        swamee_ojha_drag_coefficient,
        rouse_drag_coefficient,
    ]
}

#[test]
fn small_re_limit_is_stokes() {
    for drag in [
        cheng_drag_coefficient::<f64>,
        swamee_ojha_drag_coefficient,
        rouse_drag_coefficient,
    ] {
        for re in [1e-9, 1e-6] {
            let cd = drag(re).unwrap();
            assert!((cd / (24.0 / re) - 1.0).abs() <= 1e-3, "re={re}");
        }
    }
}

#[test]
fn drag_falls_with_re() {
    for drag in fits::<f64>() {
        let mut previous = f64::MAX;
        for re in [0.01, 0.1, 1.0, 10.0, 100.0, 1000.0] {
            let cd = drag(re).unwrap();
            assert!(cd < previous, "re={re}");
            previous = cd;
        }
    }
}

#[test]
fn factored_swamee_ojha_is_finite_at_small_re_f32() {
    assert!(swamee_ojha_drag_coefficient(1e-12_f32).unwrap().is_finite());
}

#[test]
fn range_endpoints_and_nan() {
    for (drag, re_max) in fits::<f64>().into_iter().zip([
        CHENG_RE_MAX,
        KHAN_RICHARDSON_RE_MAX,
        SWAMEE_OJHA_RE_MAX,
        ROUSE_RE_MAX,
    ]) {
        assert!(drag(re_max).is_ok());
        assert!(matches!(
            drag(re_max * (1.0 + 4.0 * f64::EPSILON)),
            Err(Error::OutOfRange { name: "re", .. })
        ));
    }
    assert!(matches!(
        rouse_drag_coefficient(f64::NAN),
        Err(Error::InvalidInput { name: "re", .. })
    ));
}

#[test]
fn f32_agrees_with_f64_at_the_same_input() {
    for ((drag32, drag64), k) in fits::<f32>()
        .into_iter()
        .zip(fits::<f64>())
        .zip([16.0, 256.0, 16.0, 16.0])
    {
        for re in [1e-3_f32, 0.7, 50.0, 2e4] {
            let cd32 = f64::from(drag32(re).unwrap());
            let cd64 = drag64(f64::from(re)).unwrap();
            assert!(
                (cd32 / cd64 - 1.0).abs() <= k * f64::from(f32::EPSILON),
                "re={re}"
            );
        }
    }
}
