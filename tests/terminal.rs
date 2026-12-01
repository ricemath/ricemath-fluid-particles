//! Tests of the terminal velocity: the replay of every fixture row with the routes O, X and P,
//! and the properties of the force balance.

mod common;

use ricemath_fluid_particles::drag_basic::{
    SCHILLER_NAUMANN_RE_MAX, schiller_naumann_drag_coefficient, stokes_drag_coefficient,
};
use ricemath_fluid_particles::terminal::{
    stokes_terminal_velocity, terminal_reynolds_number, terminal_velocity,
};
use ricemath_fluid_particles::{Error, Float};

/// Rows and error rows of `terminal_reynolds_number`, `terminal_velocity` and
/// `stokes_terminal_velocity`, the same in `values.tsv` and `values_f32.tsv`.
const COUNTS: [(usize, usize); 3] = [(51, 16), (71, 34), (37, 27)];

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let re = common::replay::<T, _>("terminal_reynolds_number", |v, a| {
        let (drag, re_max) = common::seed_drag::<T>(v);
        terminal_reynolds_number(a[0], re_max, drag)
    });
    let velocity = common::replay::<T, _>("terminal_velocity", |v, a| {
        let (drag, re_max) = common::seed_drag::<T>(v);
        terminal_velocity(a[0], a[1], a[2], a[3], a[4], re_max, drag)
    });
    let stokes = common::replay::<T, _>("stokes_terminal_velocity", |_, a| {
        stokes_terminal_velocity(a[0], a[1], a[2], a[3], a[4])
    });
    [
        (re.rows, re.error_rows),
        (velocity.rows, velocity.error_rows),
        (stokes.rows, stokes.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: with Stokes' law, `Re = Ar / 18` inside the stated range, and above it the
/// Archimedes number is out of range.
#[test]
fn stokes_reynolds_number_is_ar_over_18() {
    for ar in [1e-6_f64, 1e-3, 1.0, 17.0] {
        let re = terminal_reynolds_number(ar, 1.0, stokes_drag_coefficient::<f64>).unwrap();
        assert!(
            common::close(re, ar / 18.0, 64.0),
            "ar={ar} re={re} want={}",
            ar / 18.0
        );
    }
    assert!(matches!(
        terminal_reynolds_number(100.0_f64, 1.0, stokes_drag_coefficient::<f64>),
        Err(Error::OutOfRange { name: "ar", .. })
    ));
}

/// Route P: at the terminal Reynolds number the drag law returns the force balance.
#[test]
fn schiller_naumann_meets_the_force_balance() {
    for ar in [1.0_f64, 100.0, 1e4] {
        let re = terminal_reynolds_number(
            ar,
            SCHILLER_NAUMANN_RE_MAX,
            schiller_naumann_drag_coefficient::<f64>,
        )
        .unwrap();
        let cd = schiller_naumann_drag_coefficient(re).unwrap();
        let residual = cd * re * re - 4.0 * ar / 3.0;
        assert!(
            residual.abs() <= 1e-12 * (4.0 * ar / 3.0),
            "ar={ar} re={re} residual={residual:e}"
        );
    }
}

/// Route P: a sand grain in water settles faster as its diameter grows.
#[test]
fn terminal_velocity_rises_with_diameter() {
    let mut last = 0.0_f64;
    for diameter in [1e-5_f64, 1e-4, 3e-4, 1e-3] {
        let speed = terminal_velocity(
            diameter,
            2650.0,
            1000.0,
            1e-3,
            9.81,
            SCHILLER_NAUMANN_RE_MAX,
            schiller_naumann_drag_coefficient::<f64>,
        )
        .unwrap();
        assert!(speed > last, "diameter={diameter} speed={speed}");
        last = speed;
    }
}

/// Route P: the terminal velocity is a magnitude, so a lighter particle and a heavier one
/// with the same density difference have the same bits.
#[test]
fn lighter_and_heavier_particles_have_the_same_speed() {
    let up = terminal_velocity(
        1e-4_f64,
        500.0,
        1000.0,
        1e-3,
        9.81,
        SCHILLER_NAUMANN_RE_MAX,
        schiller_naumann_drag_coefficient::<f64>,
    )
    .unwrap();
    let down = terminal_velocity(
        1e-4_f64,
        1500.0,
        1000.0,
        1e-3,
        9.81,
        SCHILLER_NAUMANN_RE_MAX,
        schiller_naumann_drag_coefficient::<f64>,
    )
    .unwrap();
    assert_eq!(up.to_bits(), down.to_bits());
}

/// Route P: Stokes' closed form agrees with the force-balance solve under Stokes' law.
#[test]
fn stokes_closed_form_matches_the_force_balance() {
    for diameter in [1e-6_f64, 1e-5, 2e-5] {
        let closed = stokes_terminal_velocity(diameter, 2650.0, 1000.0, 1e-3, 9.81).unwrap();
        let solved = terminal_velocity(
            diameter,
            2650.0,
            1000.0,
            1e-3,
            9.81,
            1.0,
            stokes_drag_coefficient::<f64>,
        )
        .unwrap();
        assert!(
            common::close(closed, solved, 64.0),
            "diameter={diameter} closed={closed} solved={solved}"
        );
    }
}

/// A drag law that fails gives that error back. An Archimedes number of 0 is a Reynolds
/// number of 0, and the drag law is not called.
#[test]
fn drag_error_passes_through_and_zero_ar_is_zero() {
    let drag = |_: f64| Err::<f64, _>(Error::NoConvergence { reason: "x" });
    assert!(matches!(
        terminal_reynolds_number(1.0, 1.0, &drag),
        Err(Error::NoConvergence { reason: "x" })
    ));
    let zero = terminal_reynolds_number(0.0, 1.0, &drag).unwrap();
    assert_eq!(zero.to_bits(), 0);
}
