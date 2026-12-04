//! Tests of the drag laws of Stokes and Oseen and of the Schiller-Naumann correlation
//! (seed): the replay of every fixture row with the routes O, X and P, and properties.

mod common;

use ricemath_fluid_particles::drag_basic::{
    OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX, oseen_drag_coefficient,
    schiller_naumann_drag_coefficient, stokes_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

/// The rows and the error rows of each function in `values.tsv`.
const COUNTS_F64: [(usize, usize); 3] = [(16, 6), (18, 6), (25, 6)];

/// The rows and the error rows of each function in `values_f32.tsv`.
const COUNTS_F32: [(usize, usize); 3] = [(16, 7), (18, 7), (25, 7)];

fn counts(r: common::Report) -> (usize, usize) {
    (r.rows, r.error_rows)
}

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    [
        counts(common::replay::<T, _>("stokes_drag_coefficient", |_, a| {
            stokes_drag_coefficient(a[0])
        })),
        counts(common::replay::<T, _>("oseen_drag_coefficient", |_, a| {
            oseen_drag_coefficient(a[0])
        })),
        counts(common::replay::<T, _>(
            "schiller_naumann_drag_coefficient",
            |_, a| schiller_naumann_drag_coefficient(a[0]),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

/// Route P: Stokes <= Oseen and Stokes <= Schiller-Naumann, and both tend to Stokes as
/// `Re -> 0`; Oseen minus Stokes is 4.5.
#[test]
fn order_and_limits() {
    for re in [1e-9_f64, 1e-4, 0.01, 0.3, 1.0] {
        let s = stokes_drag_coefficient(re).unwrap();
        let o = oseen_drag_coefficient(re).unwrap();
        let n = schiller_naumann_drag_coefficient(re).unwrap();
        assert!(s <= o && s <= n, "re={re}");
        assert!(
            Float::abs((o - s) - 4.5) <= 4.0 * f64::EPSILON * o,
            "re={re}"
        );
    }
    let s = stokes_drag_coefficient(1e-12_f64).unwrap();
    let n = schiller_naumann_drag_coefficient(1e-12_f64).unwrap();
    assert!(common::close(n, s, 1e-8 / f64::EPSILON));
}

/// Route P: Schiller-Naumann at the end of its range is near the Newton value 0.44
/// (0.4365...), and the ends of the ranges are part of the ranges.
#[test]
fn ends_of_the_ranges() {
    let cd = schiller_naumann_drag_coefficient(SCHILLER_NAUMANN_RE_MAX).unwrap();
    assert!((0.43..0.44).contains(&cd), "{cd}");
    assert!(stokes_drag_coefficient(<f32 as Float>::from_f64(STOKES_RE_MAX)).is_ok());
    assert!(oseen_drag_coefficient(OSEEN_RE_MAX).is_ok());
    assert!(matches!(
        oseen_drag_coefficient(OSEEN_RE_MAX * (1.0 + f64::EPSILON)),
        Err(Error::OutOfRange { name: "re", .. })
    ));
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for re in [1e-6_f32, 0.01, 0.9, 3.0, 77.0, 999.0] {
        let a = schiller_naumann_drag_coefficient(re).unwrap();
        let b = schiller_naumann_drag_coefficient(f64::from(re)).unwrap();
        assert!(Float::abs(f64::from(a) - b) <= 16.0 * f64::from(f32::EPSILON) * b);
    }
}
