//! The drag coefficient of a sphere by three fits of the whole standard drag curve below the
//! drag crisis: Clift and Gauvin, Haider and Levenspiel (sphere form), and Morrison.
//!
//! Row: `DRAG-CURVE-FITS`. Spec: `spec/drag_curve.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions
//! `clift_gauvin_drag_coefficient`, `haider_levenspiel_drag_coefficient` and
//! `morrison_drag_coefficient`.
//!
//! ```text
//! Clift-Gauvin:       Cd = s * (1 + 0.152 * Re^0.677) + 0.417 / (1 + 5070 * Re^-0.94)
//! Haider-Levenspiel:  Cd = s * (1 + 0.1806 * Re^0.6459) + 0.4251 * Re / (Re + 6880.95)
//! Morrison:           Cd = s + 2.6 * (Re / 5) / (1 + (Re / 5)^1.52)
//!                          + 0.411 * x^0.06 / (1 + x^8) + Re^0.8 / 461000
//! ```
//!
//! with `s = 24 / Re` and, for Morrison, `x = Re / 263000`. `^` is [`Float::powf`].
//!
//! The published Morrison term `0.411 x^-7.94 / (1 + x^-8)` is the same value as
//! `0.411 x^0.06 / (1 + x^8)`. The published form overflows in `f32` for a small `Re` and
//! gives `NaN`. The Haider-Levenspiel term `0.4251 / (1 + 6880.95 / Re)` is written as
//! `0.4251 * Re / (Re + 6880.95)` for the same reason (design point C7 of `PLAN.md`).
//!
//! Range rule (design point C4 of `PLAN.md`): an `Re` above the upper end gives
//! [`Error::OutOfRange`] `"re"`. The ends of the ranges are the choice of this crate. The
//! drag force on the sphere is `Cd (pi d^2 / 4) (rho_fluid v^2 / 2)`.

use crate::error::{Error, check_reynolds, value};
use crate::float::Float;

/// The upper end of the stated range of [`clift_gauvin_drag_coefficient`] (`Re <= 3e5`).
///
/// The end of the range is a choice of this crate (design point C4 of `PLAN.md`).
pub const CLIFT_GAUVIN_RE_MAX: f64 = 3e5;

/// The upper end of the stated range of [`haider_levenspiel_drag_coefficient`] (`Re <= 2.6e5`).
///
/// The end of the range is a choice of this crate (design point C4 of `PLAN.md`).
pub const HAIDER_LEVENSPIEL_RE_MAX: f64 = 2.6e5;

/// The upper end of the stated range of [`morrison_drag_coefficient`] (`Re <= 1e6`).
///
/// The end of the range is a choice of this crate (design point C4 of `PLAN.md`).
pub const MORRISON_RE_MAX: f64 = 1e6;

/// The drag coefficient of a sphere by the fit of Clift and Gauvin:
/// `Cd = (24 / Re) * (1 + 0.152 * Re^0.677) + 0.417 / (1 + 5070 * Re^-0.94)`.
///
/// Computed as `s * (1 + 0.152 * re.powf(0.677)) + 0.417 / (1 + 5070 * re.powf(-0.94))`
/// with `s = 24 / re`.
///
/// # Usage
///
/// Use for a sphere on the standard drag curve below the drag crisis.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`CLIFT_GAUVIN_RE_MAX`] (3e5).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// The fit does not model the drag crisis.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`CLIFT_GAUVIN_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::clift_gauvin_drag_coefficient;
/// let cd = clift_gauvin_drag_coefficient(1000.0_f64).unwrap();
/// assert!((cd - 0.463_867_4).abs() < 1e-6);
/// ```
///
/// # See also
///
/// - [`haider_levenspiel_drag_coefficient`](crate::haider_levenspiel_drag_coefficient): another fit, up to `re = 2.6e5`.
/// - [`morrison_drag_coefficient`](crate::morrison_drag_coefficient): another fit, up to `re = 1e6`.
pub fn clift_gauvin_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, CLIFT_GAUVIN_RE_MAX)?;
    let s = T::from_f64(24.0) / re;
    let viscous = T::ONE + T::from_f64(0.152) * re.powf(T::from_f64(0.677));
    let wake = T::from_f64(0.417) / (T::ONE + T::from_f64(5070.0) * re.powf(T::from_f64(-0.94)));
    value(s * viscous + wake)
}

/// The drag coefficient of a sphere by the sphere form of Haider and Levenspiel:
/// `Cd = (24 / Re) * (1 + 0.1806 * Re^0.6459) + 0.4251 * Re / (Re + 6880.95)`.
///
/// The last term is `0.4251 * re / (re + 6880.95)`, the same
/// value as `0.4251 / (1 + 6880.95 / re)` and finite at a small `re` in `f32`. Computed with
/// `s = 24 / re` once.
///
/// # Usage
///
/// Use for a sphere. For a non-spherical particle use the shape form (see below).
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`HAIDER_LEVENSPIEL_RE_MAX`] (2.6e5).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// The last term is written so that a small `re` stays finite in `f32`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`HAIDER_LEVENSPIEL_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::haider_levenspiel_drag_coefficient;
/// let cd = haider_levenspiel_drag_coefficient(1000.0_f64).unwrap();
/// assert!((cd - 0.453_456_7).abs() < 1e-6);
/// ```
///
/// # See also
///
/// - [`haider_levenspiel_shape_drag_coefficient`](crate::haider_levenspiel_shape_drag_coefficient): takes a sphericity.
/// - [`clift_gauvin_drag_coefficient`](crate::clift_gauvin_drag_coefficient): another fit, up to `re = 3e5`.
/// - [`morrison_drag_coefficient`](crate::morrison_drag_coefficient): another fit, up to `re = 1e6`.
pub fn haider_levenspiel_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, HAIDER_LEVENSPIEL_RE_MAX)?;
    let s = T::from_f64(24.0) / re;
    let viscous = T::ONE + T::from_f64(0.1806) * re.powf(T::from_f64(0.6459));
    let wake = T::from_f64(0.4251) * re / (re + T::from_f64(6880.95));
    value(s * viscous + wake)
}

/// The drag coefficient of a sphere by Morrison's fit:
/// `Cd = 24 / Re + 2.6 (Re / 5) / (1 + (Re / 5)^1.52) + 0.411 x^0.06 / (1 + x^8) + Re^0.8 / 461000`,
/// with `x = Re / 263000`.
///
/// The third term is the published `0.411 x^-7.94 / (1 + x^-8)` written
/// so that a small `re` does not overflow in `f32`. Computed with `s = 24 / re` once.
///
/// # Usage
///
/// Use when `re` goes above the range of the other sphere fits.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`MORRISON_RE_MAX`] (1e6).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// The third term is rewritten so that a small `re` does not overflow in `f32`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`MORRISON_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::morrison_drag_coefficient;
/// let cd = morrison_drag_coefficient(1000.0_f64).unwrap();
/// assert!((cd - 0.484_056_3).abs() < 1e-6);
/// ```
///
/// # See also
///
/// - [`clift_gauvin_drag_coefficient`](crate::clift_gauvin_drag_coefficient): another fit, up to `re = 3e5`.
/// - [`haider_levenspiel_drag_coefficient`](crate::haider_levenspiel_drag_coefficient): another fit, up to `re = 2.6e5`.
pub fn morrison_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, MORRISON_RE_MAX)?;
    let s = T::from_f64(24.0) / re;
    let a = re / T::from_f64(5.0);
    let x = re / T::from_f64(263_000.0);
    let second = T::from_f64(2.6) * a / (T::ONE + a.powf(T::from_f64(1.52)));
    let third =
        T::from_f64(0.411) * x.powf(T::from_f64(0.06)) / (T::ONE + x.powf(T::from_f64(8.0)));
    let fourth = re.powf(T::from_f64(0.8)) / T::from_f64(461_000.0);
    value(((s + second) + third) + fourth)
}
