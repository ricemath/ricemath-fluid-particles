//! Replay and property tests of the sphere drag fits of Clift and Gauvin, Haider and
//! Levenspiel, and Morrison.

mod common;

use ricemath_fluid_particles::drag_curve::{
    CLIFT_GAUVIN_RE_MAX, HAIDER_LEVENSPIEL_RE_MAX, MORRISON_RE_MAX, clift_gauvin_drag_coefficient,
    haider_levenspiel_drag_coefficient, morrison_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

/// `Cd` is within a relative `1e-3` of Stokes' `24 / re`.
fn near_stokes(cd: f64, re: f64) {
    let stokes = 24.0 / re;
    assert!(
        (cd - stokes).abs() <= 1e-3 * stokes,
        "re={re} cd={cd} stokes={stokes}"
    );
}

/// The drag coefficient falls at each step of the sample.
fn falls(f: fn(f64) -> Result<f64, Error>) {
    let mut last = f64::MAX;
    for re in [0.01_f64, 0.1, 1.0, 10.0, 100.0, 1000.0] {
        let cd = f(re).unwrap();
        assert!(cd < last, "re={re} cd={cd} last={last}");
        last = cd;
    }
}

/// The `f32` value is within `16` units of `f32::EPSILON`, relative to the `f64` value.
fn f32_near_f64(narrow: fn(f32) -> Result<f32, Error>, wide: fn(f64) -> Result<f64, Error>) {
    for re in [1e-3_f32, 0.7, 50.0, 2e4] {
        let a = narrow(re).unwrap();
        let b = wide(f64::from(re)).unwrap();
        assert!(
            Float::abs(f64::from(a) - b) <= 16.0 * f64::from(f32::EPSILON) * b,
            "re={re} f32={a} f64={b}"
        );
    }
}

/// Every fixture row of the three fits replays on `f64` (routes O, X and P, and the error rows).
#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("clift_gauvin_drag_coefficient", |_, a| {
        clift_gauvin_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (35, 6));
    let r = common::replay::<f64, _>("haider_levenspiel_drag_coefficient", |_, a| {
        haider_levenspiel_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (34, 6));
    let r = common::replay::<f64, _>("morrison_drag_coefficient", |_, a| {
        morrison_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (37, 6));
}

/// Every fixture row of the three fits replays on `f32`.
#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("clift_gauvin_drag_coefficient", |_, a| {
        clift_gauvin_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (35, 7));
    let r = common::replay::<f32, _>("haider_levenspiel_drag_coefficient", |_, a| {
        haider_levenspiel_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (34, 7));
    let r = common::replay::<f32, _>("morrison_drag_coefficient", |_, a| {
        morrison_drag_coefficient(a[0])
    });
    assert_eq!((r.rows, r.error_rows), (37, 7));
}

/// Route P: as `Re` goes to 0, `Cd` goes to `24 / Re`.
#[test]
fn tends_to_stokes() {
    for re in [1e-9_f64, 1e-6] {
        near_stokes(clift_gauvin_drag_coefficient(re).unwrap(), re);
        near_stokes(haider_levenspiel_drag_coefficient(re).unwrap(), re);
        near_stokes(morrison_drag_coefficient(re).unwrap(), re);
    }
}

/// Route P: each fit falls strictly with `Re` on the sample below the drag minimum.
#[test]
fn falls_with_re() {
    falls(clift_gauvin_drag_coefficient);
    falls(haider_levenspiel_drag_coefficient);
    falls(morrison_drag_coefficient);
}

/// Route P: the stable forms stay finite at a small `Re` in `f32` (no `NaN`).
#[test]
fn stable_at_small_f32() {
    let morrison = morrison_drag_coefficient(1e-6_f32).unwrap();
    let haider = haider_levenspiel_drag_coefficient(1e-6_f32).unwrap();
    assert!(morrison.is_finite(), "{morrison}");
    assert!(haider.is_finite(), "{haider}");
}

/// Route P: each stated range includes its end and rejects one step above it.
#[test]
fn ends_of_the_ranges() {
    assert!(clift_gauvin_drag_coefficient(CLIFT_GAUVIN_RE_MAX).is_ok());
    assert!(haider_levenspiel_drag_coefficient(HAIDER_LEVENSPIEL_RE_MAX).is_ok());
    assert!(morrison_drag_coefficient(MORRISON_RE_MAX).is_ok());
    let above = 1.0 + 4.0 * f64::EPSILON;
    assert!(matches!(
        clift_gauvin_drag_coefficient(CLIFT_GAUVIN_RE_MAX * above),
        Err(Error::OutOfRange { name: "re", .. })
    ));
    assert!(matches!(
        haider_levenspiel_drag_coefficient(HAIDER_LEVENSPIEL_RE_MAX * above),
        Err(Error::OutOfRange { name: "re", .. })
    ));
    assert!(matches!(
        morrison_drag_coefficient(MORRISON_RE_MAX * above),
        Err(Error::OutOfRange { name: "re", .. })
    ));
    assert!(matches!(
        clift_gauvin_drag_coefficient(0.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
    assert!(matches!(
        clift_gauvin_drag_coefficient(-1.0),
        Err(Error::InvalidInput { name: "re", .. })
    ));
}

/// Route P: `f32` agrees with `f64` at the same `f32` input.
#[test]
fn f32_agrees_with_f64() {
    f32_near_f64(clift_gauvin_drag_coefficient, clift_gauvin_drag_coefficient);
    f32_near_f64(
        haider_levenspiel_drag_coefficient,
        haider_levenspiel_drag_coefficient,
    );
    f32_near_f64(morrison_drag_coefficient, morrison_drag_coefficient);
}
