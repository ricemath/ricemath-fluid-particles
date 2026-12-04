//! Replay and property tests for the non-spherical particle drag correlations.

mod common;

use ricemath_fluid_particles::drag_shape::{
    GANSER_RE_MAX, GANSER_SPHERICITY_MIN, HAIDER_LEVENSPIEL_SHAPE_RE_MAX,
    HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN, ganser_drag_coefficient,
    haider_levenspiel_shape_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("haider_levenspiel_shape_drag_coefficient", |_, a| {
        haider_levenspiel_shape_drag_coefficient(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (79, 9));
    let r = common::replay::<T, _>("ganser_drag_coefficient", |_, a| {
        ganser_drag_coefficient(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows), (72, 18));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

#[test]
fn ganser_sphere_limit() {
    for re in [0.01_f64, 1.0, 100.0, 1e4] {
        let expected = (24.0 / re) * (1.0 + 0.1118 * re.powf(0.6567)) + 0.4305 * re / (re + 3305.0);
        let cd = ganser_drag_coefficient(re, 1.0).unwrap();
        assert!((cd - expected).abs() <= 8.0 * f64::EPSILON * expected);
    }
}

#[test]
fn drag_rises_as_sphericity_falls() {
    let mut last_h = 0.0;
    let mut last_g = 0.0;
    for p in [1.0_f64, 0.8, 0.6, 0.4, 0.2] {
        let h = haider_levenspiel_shape_drag_coefficient(0.1, p).unwrap();
        let g = ganser_drag_coefficient(0.1, p).unwrap();
        assert!(h > last_h, "Haider-Levenspiel: p={p}");
        assert!(g > last_g, "Ganser: p={p}");
        last_h = h;
        last_g = g;
    }
}

fn input_rules<T: Float>() {
    let haider: fn(T, T) -> Result<T, Error> = haider_levenspiel_shape_drag_coefficient;
    for (drag, re_max, p_min) in [
        (
            haider,
            HAIDER_LEVENSPIEL_SHAPE_RE_MAX,
            HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN,
        ),
        (
            ganser_drag_coefficient::<T>,
            GANSER_RE_MAX,
            GANSER_SPHERICITY_MIN,
        ),
    ] {
        for p in [1.5, 0.0, -0.1, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                drag(T::ONE, T::from_f64(p)),
                Err(Error::InvalidInput {
                    name: "sphericity",
                    ..
                })
            ));
        }
        assert!(matches!(
            drag(T::ONE, T::from_f64(p_min * 0.5)),
            Err(Error::OutOfRange {
                name: "sphericity",
                ..
            })
        ));
        assert!(drag(T::ONE, T::from_f64(p_min)).is_ok());
        assert!(drag(T::from_f64(re_max), T::ONE).is_ok());
        assert!(matches!(
            drag(T::from_f64(re_max) * (T::ONE + T::EPSILON), T::ONE),
            Err(Error::OutOfRange { name: "re", .. })
        ));
        assert!(matches!(
            drag(T::from_f64(-1.0), T::from_f64(7.0)),
            Err(Error::InvalidInput { name: "re", .. })
        ));
        assert!(matches!(
            drag(T::from_f64(re_max * 2.0), T::NAN),
            Err(Error::OutOfRange { name: "re", .. })
        ));
    }
}

#[test]
fn input_domains_and_check_order() {
    input_rules::<f64>();
    input_rules::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    for re in [1e-3_f32, 0.7, 50.0, 2e4] {
        let p = 0.7_f32;
        for (a, b) in [
            (
                haider_levenspiel_shape_drag_coefficient(re, p).unwrap(),
                haider_levenspiel_shape_drag_coefficient(f64::from(re), f64::from(p)).unwrap(),
            ),
            (
                ganser_drag_coefficient(re, p).unwrap(),
                ganser_drag_coefficient(f64::from(re), f64::from(p)).unwrap(),
            ),
        ] {
            assert!((f64::from(a) - b).abs() <= 32.0 * f64::from(f32::EPSILON) * b);
        }
    }
}
