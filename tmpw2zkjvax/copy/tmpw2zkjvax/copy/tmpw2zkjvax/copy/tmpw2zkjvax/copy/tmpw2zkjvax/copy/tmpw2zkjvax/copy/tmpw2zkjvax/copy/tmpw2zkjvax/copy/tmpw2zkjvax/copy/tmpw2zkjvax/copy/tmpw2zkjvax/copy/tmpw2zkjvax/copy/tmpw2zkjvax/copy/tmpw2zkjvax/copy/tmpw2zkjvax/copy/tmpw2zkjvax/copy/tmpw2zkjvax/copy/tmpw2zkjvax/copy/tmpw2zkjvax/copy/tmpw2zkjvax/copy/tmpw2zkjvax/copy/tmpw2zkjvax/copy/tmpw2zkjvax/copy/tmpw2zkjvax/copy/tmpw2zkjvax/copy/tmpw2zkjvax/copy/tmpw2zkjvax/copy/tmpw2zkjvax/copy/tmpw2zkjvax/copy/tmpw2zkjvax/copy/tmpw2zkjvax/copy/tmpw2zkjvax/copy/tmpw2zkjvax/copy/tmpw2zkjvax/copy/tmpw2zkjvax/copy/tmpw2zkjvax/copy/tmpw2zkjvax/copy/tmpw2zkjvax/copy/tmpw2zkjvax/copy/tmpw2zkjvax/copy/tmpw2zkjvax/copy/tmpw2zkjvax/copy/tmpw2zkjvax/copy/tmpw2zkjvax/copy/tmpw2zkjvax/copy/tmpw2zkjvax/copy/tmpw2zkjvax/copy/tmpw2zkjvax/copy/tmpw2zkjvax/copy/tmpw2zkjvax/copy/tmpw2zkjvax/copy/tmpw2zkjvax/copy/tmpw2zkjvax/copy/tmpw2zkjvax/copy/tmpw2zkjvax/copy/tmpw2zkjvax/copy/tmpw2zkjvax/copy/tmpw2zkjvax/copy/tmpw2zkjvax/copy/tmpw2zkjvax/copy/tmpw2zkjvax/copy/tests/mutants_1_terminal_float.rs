//! Regression tests for float bits, packed-bed endpoints, and terminal solver decisions.

use core::cell::Cell;
use ricemath_fluid_particles::{
    Error, Float, kozeny_carman_pressure_gradient, kta_pressure_gradient,
    packed_bed_reynolds_number, stokes_drag_coefficient, stokes_transient_distance,
    terminal_reynolds_number,
};

#[test]
fn float_order_and_equal_zero_bits() {
    assert_eq!(Float::min(1.0_f32, 2.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(Float::max(2.0_f32, 1.0).to_bits(), 2.0_f32.to_bits());
    for (left, right) in [(0.0_f32, -0.0_f32), (-0.0, 0.0)] {
        assert_eq!(Float::min(left, right).to_bits(), right.to_bits());
        assert_eq!(Float::max(left, right).to_bits(), right.to_bits());
    }
    for (left, right) in [(0.0_f64, -0.0_f64), (-0.0, 0.0)] {
        assert_eq!(Float::min(left, right).to_bits(), right.to_bits());
        assert_eq!(Float::max(left, right).to_bits(), right.to_bits());
    }
}

#[test]
fn natural_logarithm_has_nonzero_values_and_domain_behavior() {
    assert_eq!(
        Float::ln(2.0_f64).to_bits(),
        core::f64::consts::LN_2.to_bits()
    );
    assert_eq!(Float::ln(0.0_f64).to_bits(), f64::NEG_INFINITY.to_bits());
    assert!(Float::ln(-1.0_f64).is_nan());
}

#[test]
fn packed_bed_upper_limits_are_inclusive() {
    // d = mu = rho = 1 gives packed-bed Re = velocity / (1 - voidage).
    let voidage = 0.375_f64;
    let velocity = 62_500.0;
    assert_eq!(
        packed_bed_reynolds_number(velocity, 1.0, 1.0, 1.0, voidage),
        Ok(100_000.0)
    );
    assert!(kta_pressure_gradient(1.0, voidage, velocity, 1.0, 1.0).is_ok());
    assert!(matches!(
        kta_pressure_gradient(1.0, voidage, velocity + 1.0, 1.0, 1.0),
        Err(Error::OutOfRange {
            name: "velocity",
            ..
        })
    ));
    assert_eq!(
        packed_bed_reynolds_number(5.0_f64, 1.0, 1.0, 1.0, 0.5),
        Ok(10.0)
    );
    assert!(kozeny_carman_pressure_gradient(1.0_f64, 0.5, 5.0, 1.0, 1.0).is_ok());
    assert!(matches!(
        kozeny_carman_pressure_gradient(1.0_f64, 0.5, 5.0 + f64::EPSILON * 4.0, 1.0, 1.0),
        Err(Error::OutOfRange {
            name: "velocity",
            ..
        })
    ));
}

#[test]
fn terminal_starts_at_exact_stokes_bound() -> Result<(), Error> {
    let calls = Cell::new(0);
    let result = terminal_reynolds_number(9.0_f64, 1.0, |re| {
        if calls.replace(calls.get() + 1) == 0 {
            assert_eq!(re.to_bits(), 0.5_f64.to_bits());
        }
        stokes_drag_coefficient(re)
    })?;
    assert_eq!(result.to_bits(), 0.5_f64.to_bits());
    // One upper, one lower, 52 midpoint evaluations, then both endpoint residuals.
    assert_eq!(calls.get(), 56);
    Ok(())
}

#[test]
fn terminal_accepts_root_exactly_at_law_limit() {
    // Cd = 48 gives the exact positive root Re = 1/2 for Ar = 9.
    let calls = Cell::new(0);
    let root = terminal_reynolds_number(9.0_f64, 0.5, |_| {
        calls.set(calls.get() + 1);
        Ok(48.0)
    });
    assert_eq!(root, Ok(0.5));
    assert_eq!(calls.get(), 56);
}

#[test]
fn terminal_range_check_accepts_exact_force_balance() {
    // Target = 24, and Cd Re^2 = 96 / 4 = 24 at the limit.
    assert_eq!(
        terminal_reynolds_number(18.0_f64, 0.5, |_| Ok(96.0)),
        Ok(0.5)
    );
}

#[test]
fn terminal_exact_midpoint_keeps_upper_endpoint() -> Result<(), Error> {
    let calls = Cell::new(0);
    let last_two = Cell::new((0_u64, 0_u64));
    let root = terminal_reynolds_number(9.0_f64, 1.0, |re| {
        calls.set(calls.get() + 1);
        last_two.set((last_two.get().1, re.to_bits()));
        // Monotone force balance, with Cd >= 24/Re and exact root 3/8.
        Ok(Float::max(24.0 / re, 256.0 / 3.0))
    })?;
    assert_eq!(root.to_bits(), 0.375_f64.to_bits());
    assert_eq!(
        last_two.get(),
        (0.375_f64.to_bits() - 1, 0.375_f64.to_bits())
    );
    assert_eq!(calls.get(), 56);
    Ok(())
}

#[test]
fn terminal_equal_residuals_choose_upper_neighbor() -> Result<(), Error> {
    // Above Re = 3/8 the law has Cd = 64, so the root is sqrt(3)/4.
    // Its adjacent floats have equal force residuals; choose the upper one.
    let lower = 3.0_f64.sqrt() / 4.0;
    let expected = f64::from_bits(lower.to_bits() + 1);
    let root = terminal_reynolds_number(9.0_f64, 1.0, |re| Ok(Float::max(24.0 / re, 64.0)))?;
    assert_eq!(root.to_bits(), expected.to_bits());
    Ok(())
}

#[test]
fn transient_half_relaxation_time_preserves_uniform_motion() -> Result<(), Error> {
    // Given equal initial and terminal speeds, displacement is exactly speed * time.
    // At time/tau = 1/2 this also fixes the branch used at the series boundary.
    let distance = stokes_transient_distance(0.5_f64, 1.0, 7.0, 7.0)?;
    assert_eq!(distance.to_bits(), 3.5_f64.to_bits());
    Ok(())
}

#[test]
fn terminal_smaller_lower_residual_selects_lower_neighbor() -> Result<(), Error> {
    // Cd = 112 gives the positive algebraic root sqrt(3/28).
    let expected = (3.0_f64 / 28.0).sqrt();
    let root = terminal_reynolds_number(9.0_f64, 1.0, |re| Ok(Float::max(24.0 / re, 112.0)))?;
    assert_eq!(root.to_bits(), expected.to_bits());
    Ok(())
}

#[test]
fn terminal_fallback_accepts_exact_force_balance_at_limit() -> Result<(), Error> {
    // Stokes' exact root is Ar/18. At Ar = 11, the initial bound rounds
    // one float below 11/18, so the range check must retry at the law limit.
    let limit = 11.0_f64 / 18.0;
    let calls = Cell::new(0);
    let root = terminal_reynolds_number(11.0_f64, limit, |re| {
        let call = calls.replace(calls.get() + 1);
        if call == 0 {
            assert_eq!(re.to_bits() + 1, limit.to_bits());
        } else if call == 1 {
            assert_eq!(re.to_bits(), limit.to_bits());
        }
        stokes_drag_coefficient(re)
    })?;
    assert_eq!(root.to_bits(), limit.to_bits());
    Ok(())
}
