//! Explicit sphere drag fits: Cheng, Khan-Richardson, Swamee-Ojha, Rouse,
//! Engelund-Hansen, Graf and Mikhailov-Freire.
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
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const CHENG_RE_MAX: f64 = 2e5;
/// The upper end of Khan-Richardson's stated Reynolds range, chosen by the crate (C4).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const KHAN_RICHARDSON_RE_MAX: f64 = 1e5;
/// The upper end of Swamee-Ojha's stated Reynolds range, chosen by the crate (C4).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const SWAMEE_OJHA_RE_MAX: f64 = 1.5e5;
/// The upper end of Rouse's stated Reynolds range, chosen by the crate (C4).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const ROUSE_RE_MAX: f64 = 2e5;

/// Gives the drag on a sphere with a short formula by Cheng. Use it when you want a simple explicit formula.
///
/// Cheng's sphere drag coefficient:
/// `Cd = (24 / re) (1 + 0.27 re)^0.43 + 0.47 (1 - exp(-0.04 re^0.38))`.
///
/// The exponential difference is evaluated with `-exp_m1(-y)`.
///
/// # Usage
///
/// Use as an explicit sphere fit from creeping flow upward.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`CHENG_RE_MAX`] (2e5).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// `exp_m1` keeps accuracy at a small `re`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`CHENG_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::cheng_drag_coefficient;
/// let cd = cheng_drag_coefficient(1e-6_f64).unwrap();
/// assert!((cd / (24.0 / 1e-6) - 1.0).abs() < 1e-3);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// It is one of the short formulas, with [`crate::khan_richardson_drag_coefficient`], [`crate::swamee_ojha_drag_coefficient`] and [`crate::rouse_drag_coefficient`]. Compare it with [`crate::schiller_naumann_drag_coefficient`] in the range  <<cut 16 chars by kit>>
/// The method is described in the article [Curve fitting](https://en.wikipedia.org/wiki/Curve_fitting).
///
/// # See also
///
/// - [`rouse_drag_coefficient`]: a shorter explicit fit.
/// - [`swamee_ojha_drag_coefficient`]: another explicit fit, up to `re = 1.5e5`.
///
/// # References
///
/// Method: `docs/methods/drag_simple.md`, section `cheng_drag_coefficient`.
/// - Cheng, N. S. (2009), Comparison of formulas for drag coefficient and settling velocity of spherical particles. Powder Technology 189(3), 395-398. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Gap: the cited work was not read (read: none, locator missing).
pub fn cheng_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, CHENG_RE_MAX)?;
    let stokes = T::from_f64(24.0) / re;
    let y = T::from_f64(0.04) * re.powf(T::from_f64(0.38));
    value(
        stokes * (T::ONE + T::from_f64(0.27) * re).powf(T::from_f64(0.43))
            - T::from_f64(0.47) * (-y).exp_m1(),
    )
}

/// Gives the drag on a sphere with a short formula by Khan and Richardson.
///
/// Khan-Richardson's sphere drag coefficient:
/// `Cd = (2.49 re^-0.328 + 0.34 re^0.067)^3.18`.
///
/// # Usage
///
/// Use when you need the Khan-Richardson form, a single power of a two-term sum.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`KHAN_RICHARDSON_RE_MAX`] (1e5).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// The power 3.18 amplifies rounding: prefer `f64` when precision matters.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`KHAN_RICHARDSON_RE_MAX`].
/// - [`Error::NoValue`]: the result overflows at a tiny `re`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::khan_richardson_drag_coefficient;
/// let cd = khan_richardson_drag_coefficient(1.0_f64).unwrap();
/// assert!(cd > 27.0 && cd < 28.0);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// It is one of the short formulas, with [`crate::cheng_drag_coefficient`], [`crate::swamee_ojha_drag_coefficient`] and [`crate::rouse_drag_coefficient`].
/// The method is described in the article [Curve fitting](https://en.wikipedia.org/wiki/Curve_fitting).
///
/// # See also
///
/// - [`cheng_drag_coefficient`]: tends to Stokes' law at a small `re`.
/// - [`schiller_naumann_drag_coefficient`](crate::schiller_naumann_drag_coefficient): correlation up to `re = 1000`.
///
/// # References
///
/// Method: `docs/methods/drag_simple.md`, section `khan_richardson_drag_coefficient`.
/// - Khan, A. R.; Richardson, J. F. (1987), The resistance to motion of a solid sphere in a fluid. Chemical Engineering Communications 62(1-6), 135-150. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Gap: the cited work was not read (read: none, locator missing).
pub fn khan_richardson_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, KHAN_RICHARDSON_RE_MAX)?;
    value(
        (T::from_f64(2.49) * re.powf(T::from_f64(-0.328))
            + T::from_f64(0.34) * re.powf(T::from_f64(0.067)))
        .powf(T::from_f64(3.18)),
    )
}

/// Gives the drag on a sphere with a short formula by Swamee and Ojha.
///
/// Swamee-Ojha's sphere drag coefficient:
/// `Cd = 0.5 [16 ((24/re)^1.6 + (130/re)^0.72)^2.5 + ((40000/re)^2 + 1)^-0.25]^0.25`.
///
/// The factored form documented above avoids raising `24/re` to the fourth power.
///
/// # Usage
///
/// Use as an explicit sphere fit that tends to Stokes' law at a small `re`.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`SWAMEE_OJHA_RE_MAX`] (1.5e5).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// The factored evaluation also works in `f32` at `re = 1e-12`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`SWAMEE_OJHA_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::swamee_ojha_drag_coefficient;
/// let cd = swamee_ojha_drag_coefficient(1e-12_f32).unwrap();
/// assert!((cd / (24.0 / 1e-12) - 1.0).abs() < 1e-3);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// It is one of the short formulas, with [`crate::cheng_drag_coefficient`], [`crate::khan_richardson_drag_coefficient`] and [`crate::rouse_drag_coefficient`].
/// The method is described in the article [Curve fitting](https://en.wikipedia.org/wiki/Curve_fitting).
///
/// # See also
///
/// - [`cheng_drag_coefficient`]: another explicit fit, up to `re = 2e5`.
/// - [`morrison_drag_coefficient`](crate::morrison_drag_coefficient): whole-curve fit up to `re = 1e6`.
///
/// # References
///
/// Method: `docs/methods/drag_simple.md`, section `swamee_ojha_drag_coefficient`.
/// - Swamee, P. K.; Ojha, C. S. P. (1991), Drag Coefficient and Fall Velocity of nonspherical particles. Journal of Hydraulic Engineering 117(5), 660-667. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Gap: the cited work was not read (read: none, locator missing).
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

/// Gives the drag on a sphere with the simple formula that Rouse proposed.
///
/// Rouse's sphere drag coefficient: `Cd = 24 / re + 3 / sqrt(re) + 0.34`.
///
/// # Usage
///
/// Use as a short explicit sphere fit.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`ROUSE_RE_MAX`] (2e5).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// Pass `re` itself, not its square root.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`ROUSE_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::rouse_drag_coefficient;
/// let cd = rouse_drag_coefficient(1.0_f64).unwrap();
/// assert!((cd - 27.34).abs() < 1e-12);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Use [`crate::rouse_drag_coefficient_batch`] for many values at once. For a more exact fit, see [`crate::clift_gauvin_drag_coefficient`] or [`crate:
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 28506 bytes)
