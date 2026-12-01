//! The drag coefficient of a sphere by four explicit fits: Cheng, Khan and Richardson,
//! Swamee and Ojha, and Rouse.
//!
//! Row `DRAG-SIMPLE-FITS`. Spec: `spec/drag_simple.yaml`. Tests: `tests/drag_simple.rs`.
//!
//! Public API (the spec holds the formula, input rules, citations and validation routes):
//!
//! ```text
//! pub const CHENG_RE_MAX: f64 = 2e5;
//! pub const KHAN_RICHARDSON_RE_MAX: f64 = 1e5;
//! pub const SWAMEE_OJHA_RE_MAX: f64 = 1.5e5;
//! pub const ROUSE_RE_MAX: f64 = 2e5;
//! pub fn cheng_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn khan_richardson_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn swamee_ojha_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! pub fn rouse_drag_coefficient<T: Float>(re: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs: `crate::error::check_reynolds(re, <NAME>_RE_MAX)` first. Each result goes through
//! `crate::error::value`. Every coefficient is `T::from_f64(<decimal>)`.
//!
//! Method (design point C7 of `PLAN.md`), `^` is `Float::powf`:
//!
//! ```text
//! Cheng:            Cd = (24 / re) * (1 + 0.27 re)^0.43 - 0.47 * exp_m1(-(0.04 * re^0.38))
//! Khan-Richardson:  Cd = (2.49 * re^-0.328 + 0.34 * re^0.067)^3.18
//! Rouse:            Cd = 24 / re + 3 / sqrt(re) + 0.34
//! Swamee-Ojha:      published: Cd = 0.5 [16 ((24/re)^1.6 + (130/re)^0.72)^2.5
//!                                        + ((40000/re)^2 + 1)^-0.25]^0.25
//!                   method:    u = 24 / re;  r = (130 / re)^0.72 * (re / 24)^1.6;
//!                              b = ((40000 / re)^2 + 1)^-0.25;
//!                              q = b * (re / 24)^4 / (16 * (1 + r)^2.5);
//!                              Cd = u * (1 + r)^0.625 * (1 + q)^0.25
//! ```
//!
//! The Swamee-Ojha method is the published form with the factor `16 u^4 (1 + r)^2.5` taken
//! out of the bracket (the same value): the published form raises `24 / re` to the power 4,
//! which overflows in `f32` for `re` below about `6e-9`, and the fixture rows at a small `re`
//! reject it. Cheng's `1 - exp(-y)` is `-exp_m1(-y)` (no cancellation at a small `re`).

use crate::error::{Error, check_reynolds, value};
use crate::float::Float;

/// The upper end of Cheng's stated Reynolds range, chosen by the crate (C4).
pub const CHENG_RE_MAX: f64 = 2e5;
/// The upper end of Khan-Richardson's stated Reynolds range, chosen by the crate (C4).
pub const KHAN_RICHARDSON_RE_MAX: f64 = 1e5;
/// The upper end of Swamee-Ojha's stated Reynolds range, chosen by the crate (C4).
pub const SWAMEE_OJHA_RE_MAX: f64 = 1.5e5;
/// The upper end of Rouse's stated Reynolds range, chosen by the crate (C4).
pub const ROUSE_RE_MAX: f64 = 2e5;

/// Cheng's sphere drag coefficient:
/// `Cd = (24 / re) (1 + 0.27 re)^0.43 + 0.47 (1 - exp(-0.04 re^0.38))`.
///
/// `re` must be finite, greater than zero and at most [`CHENG_RE_MAX`].
/// The exponential difference is evaluated with `-exp_m1(-y)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for nonfinite or nonpositive input;
/// [`Error::OutOfRange`] `"re"` above [`CHENG_RE_MAX`]; [`Error::NoValue`] if the
/// result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_simple::cheng_drag_coefficient;
/// // Near the Stokes limit, the relative correction is below 0.001.
/// let cd = cheng_drag_coefficient(1e-6_f64).unwrap();
/// assert!((cd / (24.0 / 1e-6) - 1.0).abs() < 1e-3);
/// ```
pub fn cheng_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, CHENG_RE_MAX)?;
    let stokes = T::from_f64(24.0) / re;
    let y = T::from_f64(0.04) * re.powf(T::from_f64(0.38));
    value(
        stokes * (T::ONE + T::from_f64(0.27) * re).powf(T::from_f64(0.43))
            - T::from_f64(0.47) * (-y).exp_m1(),
    )
}

/// Khan-Richardson's sphere drag coefficient:
/// `Cd = (2.49 re^-0.328 + 0.34 re^0.067)^3.18`.
///
/// `re` must be finite, greater than zero and at most [`KHAN_RICHARDSON_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for nonfinite or nonpositive input;
/// [`Error::OutOfRange`] `"re"` above [`KHAN_RICHARDSON_RE_MAX`];
/// [`Error::NoValue`] if the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient;
/// // At re = 1 the coefficient is 2.83^3.18, between 27 and 28.
/// let cd = khan_richardson_drag_coefficient(1.0_f64).unwrap();
/// assert!(cd > 27.0 && cd < 28.0);
/// ```
pub fn khan_richardson_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, KHAN_RICHARDSON_RE_MAX)?;
    value(
        (T::from_f64(2.49) * re.powf(T::from_f64(-0.328))
            + T::from_f64(0.34) * re.powf(T::from_f64(0.067)))
        .powf(T::from_f64(3.18)),
    )
}

/// Swamee-Ojha's sphere drag coefficient:
/// `Cd = 0.5 [16 ((24/re)^1.6 + (130/re)^0.72)^2.5 + ((40000/re)^2 + 1)^-0.25]^0.25`.
///
/// `re` must be finite, greater than zero and at most [`SWAMEE_OJHA_RE_MAX`].
/// The factored form documented above avoids raising `24/re` to the fourth power.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for nonfinite or nonpositive input;
/// [`Error::OutOfRange`] `"re"` above [`SWAMEE_OJHA_RE_MAX`];
/// [`Error::NoValue`] if the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient;
/// // The factored evaluation stays finite and near Stokes' law in f32.
/// let cd = swamee_ojha_drag_coefficient(1e-12_f32).unwrap();
/// assert!(cd.is_finite());
/// assert!((cd / (24.0 / 1e-12) - 1.0).abs() < 1e-3);
/// ```
pub fn swamee_ojha_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, SWAMEE_OJHA_RE_MAX)?;
    let u = T::from_f64(24.0) / re;
    let r = (T::from_f64(130.0) / re).powf(T::from_f64(0.72))
        * (re / T::from_f64(24.0)).powf(T::from_f64(1.6));
    let b = ((T::from_f64(40000.0) / re).powf(T::from_f64(2.0)) + T::ONE).powf(T::from_f64(-0.25));
    let q = b * (re / T::from_f64(24.0)).powf(T::from_f64(4.0))
        / (T::from_f64(16.0) * (T::ONE + r).powf(T::from_f64(2.5)));
    value(u * (T::ONE + r).powf(T::from_f64(0.625)) * (T::ONE + q).powf(T::from_f64(0.25)))
}

/// Rouse's sphere drag coefficient: `Cd = 24 / re + 3 / sqrt(re) + 0.34`.
///
/// `re` must be finite, greater than zero and at most [`ROUSE_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for nonfinite or nonpositive input;
/// [`Error::OutOfRange`] `"re"` above [`ROUSE_RE_MAX`]; [`Error::NoValue`] if the
/// result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_simple::rouse_drag_coefficient;
/// // At re = 1, Cd = 24 + 3 + 0.34.
/// let cd = rouse_drag_coefficient(1.0_f64).unwrap();
/// assert!((cd - 27.34).abs() < 1e-12);
/// ```
pub fn rouse_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, ROUSE_RE_MAX)?;
    value(T::from_f64(24.0) / re + T::from_f64(3.0) / re.sqrt() + T::from_f64(0.34))
}

/// The upper end of Engelund-Hansen's stated Reynolds range, chosen by the crate.
pub const ENGELUND_HANSEN_RE_MAX: f64 = 2e5;
/// The upper end of Graf's stated Reynolds range, chosen by the crate.
pub const GRAF_RE_MAX: f64 = 2e5;
/// The upper end of Mikhailov-Freire's stated Reynolds range, chosen by the crate.
pub const MIKHAILOV_FREIRE_RE_MAX: f64 = 118_300.0;

/// Engelund-Hansen's sphere drag coefficient: `Cd = 24 / re + 1.5`.
///
/// `re` must be finite, greater than zero and at most [`ENGELUND_HANSEN_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for nonfinite or nonpositive input;
/// [`Error::OutOfRange`] `"re"` above [`ENGELUND_HANSEN_RE_MAX`];
/// [`Error::NoValue`] if the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_simple::engelund_hansen_drag_coefficient;
/// assert!((engelund_hansen_drag_coefficient(1.0_f64).unwrap() - 25.5).abs() < 1e-12);
/// ```
pub fn engelund_hansen_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, ENGELUND_HANSEN_RE_MAX)?;
    value(T::from_f64(24.0) / re + T::from_f64(1.5))
}

/// Graf's sphere drag coefficient: `Cd = 24 / re + 7.3 / (1 + sqrt(re)) + 0.25`.
///
/// `re` must be finite, greater than zero and at most [`GRAF_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for nonfinite or nonpositive input;
/// [`Error::OutOfRange`] `"re"` above [`GRAF_RE_MAX`];
/// [`Error::NoValue`] if the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_simple::graf_drag_coefficient;
/// assert!((graf_drag_coefficient(1.0_f64).unwrap() - 27.9).abs() < 1e-12);
/// ```
pub fn graf_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, GRAF_RE_MAX)?;
    value(T::from_f64(24.0) / re + T::from_f64(7.3) / (T::ONE + re.sqrt()) + T::from_f64(0.25))
}

/// Mikhailov-Freire's sphere drag coefficient, evaluated as a rational fit in Horner form.
///
/// `Cd = (3808/681) (a0 + re (a1 + a2 re)) / (b0 + re (b1 - b2 re)) / re`,
/// with `a = (1617933/2030, 178861/1063, 1219/1084)` and
/// `b = (77531/422, 13529/976, 1/71154)` (unchecked coefficients, C8).
/// `re` must be finite, greater than zero and at most [`MIKHAILOV_FREIRE_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for nonfinite or nonpositive input;
/// [`Error::OutOfRange`] `"re"` above [`MIKHAILOV_FREIRE_RE_MAX`];
/// [`Error::NoValue`] if the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_simple::mikhailov_freire_drag_coefficient;
/// assert!(mikhailov_freire_drag_coefficient(100.0_f32).unwrap() > 0.0);
/// ```
pub fn mikhailov_freire_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, MIKHAILOV_FREIRE_RE_MAX)?;
    let a = T::from_f64(1_617_933.0 / 2030.0)
        + re * (T::from_f64(178_861.0 / 1063.0) + T::from_f64(1219.0 / 1084.0) * re);
    let b = T::from_f64(77_531.0 / 422.0)
        + re * (T::from_f64(13_529.0 / 976.0) - T::from_f64(1.0 / 71_154.0) * re);
    value(T::from_f64(3808.0 / 681.0) * a / b / re)
}
