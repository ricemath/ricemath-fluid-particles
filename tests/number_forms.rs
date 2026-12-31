//! Exact-number forms preserve the plain API and its domain checks.

use ricemath_fluid_particles::{
    Error, Fraction, bed_height_at_voidage_ratio, schiller_naumann_drag_coefficient_ratio,
    stokes_drag_coefficient, stokes_drag_coefficient_ratio, stokes_relaxation_time_ratio,
};

#[test]
fn integer_widths_and_fractions_use_the_root_exports() {
    // Given each integer width, when passed to a root form, then the exact result agrees.
    let expected = Fraction::from_int(24);
    assert_eq!(stokes_drag_coefficient_ratio(1_i32), Ok(expected));
    assert_eq!(stokes_drag_coefficient_ratio(1_u32), Ok(expected));
    assert_eq!(stokes_drag_coefficient_ratio(1_i64), Ok(expected));
    assert_eq!(stokes_drag_coefficient_ratio(1_u64), Ok(expected));
    assert_eq!(
        stokes_drag_coefficient_ratio((1, 3)),
        Ok(Fraction::from_int(72))
    );
    assert_eq!(
        stokes_drag_coefficient_ratio(expected),
        stokes_drag_coefficient_ratio(24_i32)
    );
    assert_eq!(stokes_drag_coefficient(1_f32), Ok(24_f32));
}

#[test]
fn exact_arithmetic_keeps_large_integer_information() {
    // Given an integer above 2^53, when the formula is exact, then no low bit is lost.
    let density = 9_007_199_254_740_993_i64;
    assert_eq!(
        stokes_relaxation_time_ratio(1_i32, density, 1_u64),
        Fraction::new(i128::from(density), 18).ok_or(Error::NoValue {
            reason: "invalid ratio"
        }),
    );
    assert_eq!(
        bed_height_at_voidage_ratio(2_i32, (1, 4), (1, 2)),
        Ok(Fraction::from_int(3)),
    );
}

#[test]
fn rounded_forms_convert_ratios_once_and_reject_inexact_integers() {
    // Given a rounded form, when exact inputs are converted, then the plain result is retained.
    assert_eq!(
        schiller_naumann_drag_coefficient_ratio((1, 3)),
        ricemath_fluid_particles::schiller_naumann_drag_coefficient(1_f64 / 3.0),
    );
    assert!(matches!(
        schiller_naumann_drag_coefficient_ratio(9_007_199_254_740_993_i64),
        Err(Error::InvalidInput { .. }),
    ));
}

#[test]
fn domain_errors_and_zero_denominators_are_retained() {
    // Given invalid exact inputs, when a form runs, then conversion and plain domain checks fail.
    assert!(stokes_drag_coefficient_ratio((1, 0)).is_err());
    assert!(schiller_naumann_drag_coefficient_ratio((1, 0)).is_err());
    assert_eq!(
        stokes_drag_coefficient_ratio(0_i32).err(),
        stokes_drag_coefficient(0_f64).err()
    );
    assert_eq!(
        stokes_drag_coefficient_ratio(2_i32).err(),
        stokes_drag_coefficient(2_f64).err()
    );
    assert!(stokes_relaxation_time_ratio(1_i32, 1_i32, 0_i32).is_err());
}
