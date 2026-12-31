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
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const CLIFT_GAUVIN_RE_MAX: f64 = 3e5;

/// The upper end of the stated range of [`haider_levenspiel_drag_coefficient`] (`Re <= 2.6e5`).
///
/// The end of the range is a choice of this crate (design point C4 of `PLAN.md`).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const HAIDER_LEVENSPIEL_RE_MAX: f64 = 2.6e5;

/// The upper end of the stated range of [`morrison_drag_coefficient`] (`Re <= 1e6`).
///
/// The end of the range is a choice of this crate (design point C4 of `PLAN.md`).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const MORRISON_RE_MAX: f64 = 1e6;

/// Upper end of [`almedeij_drag_coefficient`], a choice of this crate (C4 of `PLAN.md`).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const ALMEDEIJ_RE_MAX: f64 = 1e6;
/// Lower end of [`ceylan_drag_coefficient`], a choice of this crate (C4 of `PLAN.md`).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const CEYLAN_RE_MIN: f64 = 0.1;
/// Upper end of [`ceylan_drag_coefficient`], a choice of this crate (C4 of `PLAN.md`).
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const CEYLAN_RE_MAX: f64 = 1e6;

/// Gives the drag on a sphere over a very wide range of flow speed. Use it when the flow can be fast.
///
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
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Pick it when the flow can be fast. [`crate::haider_levenspiel_drag_coefficient`] and [`crate::morrison_drag_coefficient`] cover the same curve with other fits. [`crate::drag_coefficient`] lets you choose among them with one setting.
/// The method is described in the article [Drag crisis](https://en.wikipedia.org/wiki/Drag_crisis).
///
/// # See also
///
/// - [`haider_levenspiel_drag_coefficient`]: another fit, up to `re = 2.6e5`.
/// - [`morrison_drag_coefficient`]: another fit, up to `re = 1e6`.
///
/// # References
///
/// Method: `docs/methods/drag_curve.md`, section `clift_gauvin_drag_coefficient`.
/// - Gap: source not yet in the register; no source text was read.
pub fn clift_gauvin_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, CLIFT_GAUVIN_RE_MAX)?;
    let s = T::from_f64(24.0) / re;
    let viscous = T::ONE + T::from_f64(0.152) * re.powf(T::from_f64(0.677));
    let wake = T::from_f64(0.417) / (T::ONE + T::from_f64(5070.0) * re.powf(T::from_f64(-0.94)));
    value(s * viscous + wake)
}

/// Gives the drag on a sphere with the sphere form of the Haider and Levenspiel fit.
///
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
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// For a grain that is not round, use [`crate::haider_levenspiel_shape_drag_coefficient`], which has the same authors and takes the sphericity. For other fits of the sphere curve, see [`crate::clift_gauvin_drag_coefficient`] and [`crate::morrison_drag_coefficient`].
/// The method is described in the article [Curve fitting](https://en.wikipedia.org/wiki/Curve_fitting).
///
/// # See also
///
/// - [`haider_levenspiel_shape_drag_coefficient`](crate::haider_levenspiel_shape_drag_coefficient): takes a sphericity.
/// - [`clift_gauvin_drag_coefficient`]: another fit, up to `re = 3e5`.
/// - [`morrison_drag_coefficient`]: another fit, up to `re = 1e6`.
///
/// # References
///
/// Method: `docs/methods/drag_curve.md`, section `haider_levenspiel_drag_coefficient`.
/// - Haider, A.; Levenspiel, O. (1989), Drag coefficient and terminal velocity of spherical and nonspherical particles. Powder Technology 58(1), 63-70. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Gap: the cited work was not read (read: none, locator missing).
pub fn haider_levenspiel_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, HAIDER_LEVENSPIEL_RE_MAX)?;
    let s = T::from_f64(24.0) / re;
    let viscous = T::ONE + T::from_f64(0.1806) * re.powf(T::from_f64(0.6459));
    let wake = T::from_f64(0.4251) * re / (re + T::from_f64(6880.95));
    value(s * viscous + wake)
}

/// Gives the drag on a sphere for the widest range of the sphere fits of this library.
///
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
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Use it when `Re` is above the range of [`crate::clift_gauvin_drag_coefficient`] (3e5). [`crate::drag_coefficient`] can call it with `DragLaw::Morrison`.
/// The method is described in the article [Drag crisis](https://en.wikipedia.org/wiki/Drag_crisis).
///
/// # See also
///
/// - [`clift_gauvin_drag_coefficient`]: another fit, up to `re = 3e5`.
/// - [`haider_levenspiel_drag_coefficient`]: another fit, up to `re = 2.6e5`.
///
/// # References
///
/// Method: `docs/methods/drag_curve.md`, section `morrison_drag_coefficient`.
/// - Morrison, F. A. (2013), An Introduction to Fluid Mechanics. Cambridge University Press. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Gap: the cited work was not read (read: none, locator missing).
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

/// The drag coefficient of a sphere by the fit of Almedeij:
/// `Cd = (1 / (1 / (p1 + p2) + 1 / p3) + p4)^0.1`, with
/// `p1 = (24 / Re)^10 + (21 Re^-0.67)^10 + (4 Re^-0.33)^10 + 0.4^10`,
/// `p2 = 1 / ((0.148 Re^0.11)^-10 + 0.5^-10)`, `p3 = (1.57e8 Re^-1.625)^10` and
/// `p4 = 1 / ((6e-17 Re^2.63)^-10 + 0.2^-10)`.
///
/// `re` is the particle Reynolds number: finite, greater than 0 and at most
/// [`ALMEDEIJ_RE_MAX`]. The plain form overflows in `f32` (`p3`), so with
/// `m = max(24 / Re, 21 Re^-0.67, 4 Re^-0.33, 0.4)` each base is divided by `m` before the
/// power 10: `Cd = m (1 / (1 / s1 + 1 / s3) + p4 / m^10)^0.1`, with `s1 = (p1 + p2) / m^10`
/// and `s3 = p3 / m^10` (`1 / inf` is 0).
///
/// # Usage
///
/// Use for a sphere when `re` goes up to [`ALMEDEIJ_RE_MAX`] (1e6).
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`ALMEDEIJ_RE_MAX`].
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::drag_curve::almedeij_drag_coefficient;
/// let cd = almedeij_drag_coefficient(1e-6_f64).unwrap();
/// assert!((cd / (24.0 / 1e-6) - 1.0).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`morrison_drag_coefficient`]: another fit, up to `re = 1e6`.
/// - [`ceylan_drag_coefficient`]: a fit from `re = 0.1` to `re = 1e6`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for an `re` that is not finite or not greater than 0;
/// [`Error::OutOfRange`] `"re"` above [`ALMEDEIJ_RE_MAX`]; [`Error::NoValue`] when the
/// result is not a finite value of the type.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/drag_curve.md`, section `almedeij_drag_coefficient`.
/// - Gap: source not yet in the register; no source text was read.
pub fn almedeij_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, ALMEDEIJ_RE_MAX)?;
    let ten = T::from_f64(10.0);
    let a = T::from_f64(24.0) / re;
    let b = T::from_f64(21.0) * re.powf(T::from_f64(-0.67));
    let c = T::from_f64(4.0) * re.powf(T::from_f64(-0.33));
    let d = T::from_f64(0.4);
    let m = a.max(b).max(c).max(d);
    let p1 = (a / m).powf(ten) + (b / m).powf(ten) + (c / m).powf(ten) + (d / m).powf(ten);
    // `m^10` is infinite at a small `re` in `f32`: the two terms divided by it are then 0.
    let scale = m.powf(ten);
    let p2 = T::ONE
        / ((T::from_f64(0.148) * re.powf(T::from_f64(0.11))).powf(-ten)
            + T::from_f64(0.5).powf(-ten));
    let s1 = p1 + p2 / scale;
    let s3 = (T::from_f64(1.57e8) * re.powf(T::from_f64(-1.625)) / m).powf(ten);
    let p4 = T::ONE
        / ((T::from_f64(6e-17) * re.powf(T::from_f64(2.63))).powf(-ten)
            + T::from_f64(0.2).powf(-ten));
    let sum = T::ONE / (T::ONE / s1 + T::ONE / s3) + p4 / scale;
    value(m * sum.powf(T::from_f64(0.1)))
}

/// The drag coefficient of a sphere by the complete correlation of Ceylan:
/// `Cd = 1 - 0.5 exp(0.182) + 10.11 Re^(-2/3) exp(0.952 Re^(-1/4)) -
/// 0.03859 Re^(-4/3) exp(1.30 Re^(-1/2)) + 0.037e-4 Re exp(-0.125e-4 Re) -
/// 0.116e-10 Re^2 exp(-0.444e-5 Re)`.
///
/// `re` is the particle Reynolds number: finite, at least [`CEYLAN_RE_MIN`] and at most
/// [`CEYLAN_RE_MAX`]. The terms are added from left to right.
///
/// # Usage
///
/// Use for a sphere when `re` is not below 0.1.
/// Input: `re`, the particle Reynolds number (no unit), [`CEYLAN_RE_MIN`] (0.1) `<= re <=`
/// [`CEYLAN_RE_MAX`] (1e6).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// For creeping flow below the lower end, use another fit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::Error;
/// use ricemath_fluid_particles::drag_curve::ceylan_drag_coefficient;
/// let slow = ceylan_drag_coefficient(0.1_f64).unwrap();
/// let fast = ceylan_drag_coefficient(1000.0_f64).unwrap();
/// assert!(slow > fast && fast > 0.0);
/// let below = ceylan_drag_coefficient(0.05_f64);
/// assert!(matches!(below, Err(Error::OutOfRange { name: "re", .. })));
/// ```
///
/// # See also
///
/// - [`almedeij_drag_coefficient`]: a fit with no lower end above zero.
/// - [`morrison_drag_coefficient`]: another fit, up to `re = 1e6`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for an `re` that is not finite or not greater than 0;
/// [`Error::OutOfRange`] `"re"` below [`CEYLAN_RE_MIN`] or above [`CEYLAN_RE_MAX`];
/// [`Error::NoValue`] when the result is not a finite value of the type.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/drag_curve.md`, section `ceylan_drag_coefficient`.
/// - Gap: source not yet in the register; no source text was read.
pub fn ceylan_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, CEYLAN_RE_MAX)?;
    if re < T::from_f64(CEYLAN_RE_MIN) {
        return Err(Error::OutOfRange {
            name: "re",
            reason: "below the lower end of the stated range of the correlation",
        });
    }
    let first = T::ONE - T::from_f64(0.5) * T::from_f64(0.182).exp();
    let second = T::from_f64(10.11)
        * re.powf(T::from_f64(-2.0 / 3.0))
        * (T::from_f64(0.952) * re.powf(T::from_f64(-0.25))).exp();
    let third = T::from_f64(0.03859)
        * re.powf(T::from_f64(-4.0 / 3.0))
        * (T::from_f64(1.30) * re.powf(T::from_f64(-0.5))).exp();
    let fourth = T::from_f64(0.037e-4) * re * (T::from_f64(-0.125e-4) * re).exp();
    let fifth = T::from_f64(0.116e-10) * re * re * (T::from_f64(-0.444e-5) * re).exp();
    value((((first + second) - third) + fourth) - fifth)
}

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError};

/// First-order uncertainty for [`clift_gauvin_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::clift_gauvin_drag_coefficient_u, uncertain::Measured};
/// let result = clift_gauvin_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`clift_gauvin_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `clift_gauvin_drag_coefficient`; its sources are listed there.
/// - Gap: same as `clift_gauvin_drag_coefficient`; source not yet in the register; no source text was read.
pub fn clift_gauvin_drag_coefficient_u<T: Float>(
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = clift_gauvin_drag_coefficient(re.value())?;
    uncertain::measured_drag(value, re, "clift_gauvin", 0.0, CLIFT_GAUVIN_RE_MAX)
}

/// First-order uncertainty for [`clift_gauvin_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::clift_gauvin_drag_coefficient_propagate, uncertain::Measured};
/// let result = clift_gauvin_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`clift_gauvin_drag_coefficient_u`]
///
/// # References
///
/// Same method as `clift_gauvin_drag_coefficient`; its sources are listed there.
/// - Gap: same as `clift_gauvin_drag_coefficient`; source not yet in the register; no source text was read.
pub fn clift_gauvin_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = clift_gauvin_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        0.0,
        T::from_f64(CLIFT_GAUVIN_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("clift_gauvin", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

/// First-order uncertainty for [`haider_levenspiel_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::haider_levenspiel_drag_coefficient_u, uncertain::Measured};
/// let result = haider_levenspiel_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`haider_levenspiel_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `haider_levenspiel_drag_coefficient`; its sources are listed there.
/// - Gap: same as `haider_levenspiel_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn haider_levenspiel_drag_coefficient_u<T: Float>(
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = haider_levenspiel_drag_coefficient(re.value())?;
    uncertain::measured_drag(
        value,
        re,
        "haider_levenspiel",
        0.0,
        HAIDER_LEVENSPIEL_RE_MAX,
    )
}

/// First-order uncertainty for [`haider_levenspiel_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::haider_levenspiel_drag_coefficient_propagate, uncertain::Measured};
/// let result = haider_levenspiel_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`haider_levenspiel_drag_coefficient_u`]
///
/// # References
///
/// Same method as `haider_levenspiel_drag_coefficient`; its sources are listed there.
/// - Gap: same as `haider_levenspiel_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn haider_levenspiel_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = haider_levenspiel_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        0.0,
        T::from_f64(HAIDER_LEVENSPIEL_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("haider_levenspiel", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

/// First-order uncertainty for [`morrison_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::morrison_drag_coefficient_u, uncertain::Measured};
/// let result = morrison_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`morrison_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `morrison_drag_coefficient`; its sources are listed there.
/// - Gap: same as `morrison_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn morrison_drag_coefficient_u<T: Float>(
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = morrison_drag_coefficient(re.value())?;
    uncertain::measured_drag(value, re, "morrison", 0.0, MORRISON_RE_MAX)
}

/// First-order uncertainty for [`morrison_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::morrison_drag_coefficient_propagate, uncertain::Measured};
/// let result = morrison_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`morrison_drag_coefficient_u`]
///
/// # References
///
/// Same method as `morrison_drag_coefficient`; its sources are listed there.
/// - Gap: same as `morrison_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn morrison_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = morrison_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        0.0,
        T::from_f64(MORRISON_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("morrison", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

/// First-order uncertainty for [`almedeij_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::almedeij_drag_coefficient_u, uncertain::Measured};
/// let result = almedeij_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`almedeij_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `almedeij_drag_coefficient`; its sources are listed there.
/// - Gap: same as `almedeij_drag_coefficient`; source not yet in the register; no source text was read.
pub fn almedeij_drag_coefficient_u<T: Float>(
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = almedeij_drag_coefficient(re.value())?;
    uncertain::measured_drag(value, re, "almedeij", 0.0, ALMEDEIJ_RE_MAX)
}

/// First-order uncertainty for [`almedeij_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::almedeij_drag_coefficient_propagate, uncertain::Measured};
/// let result = almedeij_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`almedeij_drag_coefficient_u`]
///
/// # References
///
/// Same method as `almedeij_drag_coefficient`; its sources are listed there.
/// - Gap: same as `almedeij_drag_coefficient`; source not yet in the register; no source text was read.
pub fn almedeij_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = almedeij_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        0.0,
        T::from_f64(ALMEDEIJ_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("almedeij", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

/// First-order uncertainty for [`ceylan_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::ceylan_drag_coefficient_u, uncertain::Measured};
/// let result = ceylan_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`ceylan_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `ceylan_drag_coefficient`; its sources are listed there.
/// - Gap: same as `ceylan_drag_coefficient`; source not yet in the register; no source text was read.
pub fn ceylan_drag_coefficient_u<T: Float>(
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = ceylan_drag_coefficient(re.value())?;
    uncertain::measured_drag(value, re, "ceylan", CEYLAN_RE_MIN, CEYLAN_RE_MAX)
}

/// First-order uncertainty for [`ceylan_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_curve::ceylan_drag_coefficient_propagate, uncertain::Measured};
/// let result = ceylan_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`ceylan_drag_coefficient_u`]
///
/// # References
///
/// Same method as `ceylan_drag_coefficient`; its sources are listed there.
/// - Gap: same as `ceylan_drag_coefficient`; source not yet in the register; no source text was read.
pub fn ceylan_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = ceylan_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        CEYLAN_RE_MIN,
        T::from_f64(CEYLAN_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("ceylan", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

#[rustfmt::skip]
#[path = "generated/drag_curve.rs"]
mod forms;
pub use forms::*;
