//! The drag coefficient of a non-spherical particle from its sphericity: the correlations of
//! Haider and Levenspiel and of Ganser (isometric particles).
//!
//! Row `DRAG-NON-SPHERICAL`. Spec: `spec/drag_shape.yaml`; tests: `tests/drag_shape.rs`.
//!
//! Public items (the spec holds the formula, input rules, citations and routes):
//!
//! ```text
//! pub const HAIDER_LEVENSPIEL_SHAPE_RE_MAX: f64 = 2.6e5;
//! pub const HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN: f64 = 0.026;
//! pub const GANSER_RE_MAX: f64 = 1e5;
//! pub const GANSER_SPHERICITY_MIN: f64 = 0.1;
//! pub fn haider_levenspiel_shape_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error>
//! pub fn ganser_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error>
//! ```
//!
//! `re` is the Reynolds number with the diameter of the sphere of the same volume;
//! `sphericity` is the surface of that sphere over the surface of the particle.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in this order: `crate::error::check_reynolds(re, <NAME>_RE_MAX)`; then
//! `sphericity`: not finite, at most 0 or above 1 is `Error::InvalidInput { name:
//! "sphericity", .. }`; below the `<NAME>_SPHERICITY_MIN` constant (converted with
//! `T::from_f64`) is `Error::OutOfRange { name: "sphericity", .. }`. Each result goes through
//! `crate::error::value`. Every coefficient is `T::from_f64(<decimal>)`.
//!
//! Method (design point C7 of `PLAN.md`), `p` is the sphericity, `^` is `Float::powf`, each
//! polynomial in Horner form exactly as written:
//!
//! ```text
//! Haider-Levenspiel: A = exp(2.3288 + p * (-6.4581 + p * 2.4486))
//!                    B = 0.0964 + 0.5565 * p
//!                    C = exp(4.905 + p * (-13.8944 + p * (18.4222 + p * -10.2599)))
//!                    D = exp(1.4681 + p * (12.2584 + p * (-20.7322 + p * 15.8855)))
//!                    Cd = (24 / re) * (1 + A * re^B) + C * re / (re + D)
//! Ganser:            w = sqrt(p);  k1 = 3 * w / (w + 2)
//!                    k2 = 10^(1.8148 * (-log10(p))^0.5743)      (k2 = 1 at p = 1)
//!                    r = re * k1 * k2
//!                    Cd = k2 * ((24 / r) * (1 + 0.1118 * r^0.6567) + 0.4305 * r / (r + 3305))
//! ```
//!
//! The Ganser factors are the isometric forms without a wall: `k1 = (1/3 + 2/3 p^-1/2)^-1`
//! (the Stokes shape factor) and `k2` (the Newton shape factor). At `p = 1` the term
//! `-log10(1)` is `-0.0` and `powf(-0.0, 0.5743)` is `0`, so `k2 = 1`.

use crate::error::{Error, check_reynolds, value};
use crate::float::Float;

/// Upper Reynolds number of the Haider-Levenspiel shape range, a crate choice.
pub const HAIDER_LEVENSPIEL_SHAPE_RE_MAX: f64 = 2.6e5;
/// Lower sphericity of the Haider-Levenspiel shape range, a crate choice.
pub const HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN: f64 = 0.026;
/// Upper Reynolds number of the Ganser range, a crate choice.
pub const GANSER_RE_MAX: f64 = 1e5;
/// Lower sphericity of the Ganser range, a crate choice.
pub const GANSER_SPHERICITY_MIN: f64 = 0.1;

/// Checks the physical domain before the stated lower sphericity bound.
fn check_sphericity<T: Float>(sphericity: T, minimum: f64) -> Result<(), Error> {
    if !sphericity.is_finite() || sphericity <= T::ZERO || sphericity > T::ONE {
        return Err(Error::InvalidInput {
            name: "sphericity",
            reason: "must be finite, greater than 0 and at most 1",
        });
    }
    if sphericity < T::from_f64(minimum) {
        return Err(Error::OutOfRange {
            name: "sphericity",
            reason: "below the lower end of the stated range of the correlation",
        });
    }
    Ok(())
}

/// Haider-Levenspiel drag coefficient: `Cd = (24/re)(1 + A re^B) + C re/(re + D)`.
/// The coefficients `A`, `B`, `C` and `D` are the sphericity polynomials in the module doc.
///
/// # Usage
///
/// Use for a non-spherical particle of known sphericity, including a low one.
/// `re` (no unit) uses the equal-volume sphere diameter, `0 < re <=` [`HAIDER_LEVENSPIEL_SHAPE_RE_MAX`] (2.6e5).
/// `sphericity` is that sphere's surface over the particle's surface, at most 1 and
/// at least [`HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN`] (0.026). Do not pass the inverse ratio or a percentage.
/// `re` is checked first, then `sphericity`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is not finite or not above 0, or `sphericity` is not
///   finite or not in `(0, 1]`.
/// - [`Error::OutOfRange`]: `re` is above [`HAIDER_LEVENSPIEL_SHAPE_RE_MAX`], or `sphericity` is below
///   [`HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN`].
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::haider_levenspiel_shape_drag_coefficient;
/// let rough = haider_levenspiel_shape_drag_coefficient(100.0_f64, 0.7).unwrap();
/// let sphere = haider_levenspiel_shape_drag_coefficient(100.0_f64, 1.0).unwrap();
/// assert!(rough > sphere);
/// ```
///
/// # See also
///
/// - [`ganser_drag_coefficient`](crate::ganser_drag_coefficient): isometric particles, narrower ranges.
/// - [`haider_levenspiel_drag_coefficient`](crate::haider_levenspiel_drag_coefficient): the sphere form, no sphericity.
pub fn haider_levenspiel_shape_drag_coefficient<T: Float>(
    re: T,
    sphericity: T,
) -> Result<T, Error> {
    check_reynolds(re, HAIDER_LEVENSPIEL_SHAPE_RE_MAX)?;
    check_sphericity(sphericity, HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN)?;
    let p = sphericity;
    let a = (T::from_f64(2.3288) + p * (T::from_f64(-6.4581) + p * T::from_f64(2.4486))).exp();
    let b = T::from_f64(0.0964) + T::from_f64(0.5565) * p;
    let c = (T::from_f64(4.905)
        + p * (T::from_f64(-13.8944) + p * (T::from_f64(18.4222) + p * T::from_f64(-10.2599))))
    .exp();
    let d = (T::from_f64(1.4681)
        + p * (T::from_f64(12.2584) + p * (T::from_f64(-20.7322) + p * T::from_f64(15.8855))))
    .exp();
    value((T::from_f64(24.0) / re) * (T::ONE + a * re.powf(b)) + c * re / (re + d))
}

/// Ganser drag coefficient for an isometric particle:
/// `Cd = k2 [(24/r)(1 + 0.1118 r^0.6567) + 0.4305 r/(r + 3305)]`,
/// where `r = re k1 k2`, `k1 = 3 sqrt(p)/(sqrt(p) + 2)` and
/// `k2 = 10^(1.8148 (-log10(p))^0.5743)`, with `p = sphericity`.
///
/// # Usage
///
/// Use for an isometric non-spherical particle, without a wall correction.
/// `re` (no unit) uses the equal-volume sphere diameter, `0 < re <=` [`GANSER_RE_MAX`] (1e5).
/// `sphericity` is that sphere's surface over the particle's surface, at most 1 and
/// at least [`GANSER_SPHERICITY_MIN`] (0.1). Do not pass the inverse ratio or a percentage.
/// `re` is checked first, then `sphericity`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is not finite or not above 0, or `sphericity` is not
///   finite or not in `(0, 1]`.
/// - [`Error::OutOfRange`]: `re` is above [`GANSER_RE_MAX`], or `sphericity` is below
///   [`GANSER_SPHERICITY_MIN`].
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::ganser_drag_coefficient;
/// let rough = ganser_drag_coefficient(100.0_f64, 0.7).unwrap();
/// let sphere = ganser_drag_coefficient(100.0_f64, 1.0).unwrap();
/// assert!(rough > sphere);
/// ```
///
/// # See also
///
/// - [`haider_levenspiel_shape_drag_coefficient`](crate::haider_levenspiel_shape_drag_coefficient): wider `re` and sphericity ranges.
/// - [`clift_gauvin_drag_coefficient`](crate::clift_gauvin_drag_coefficient): a fit for a sphere.
pub fn ganser_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error> {
    check_reynolds(re, GANSER_RE_MAX)?;
    check_sphericity(sphericity, GANSER_SPHERICITY_MIN)?;
    let w = sphericity.sqrt();
    let k1 = T::from_f64(3.0) * w / (w + T::TWO);
    let k2 = T::from_f64(10.0)
        .powf(T::from_f64(1.8148) * (-sphericity.log10()).powf(T::from_f64(0.5743)));
    let r = re * k1 * k2;
    value(
        k2 * ((T::from_f64(24.0) / r)
            * (T::ONE + T::from_f64(0.1118) * r.powf(T::from_f64(0.6567)))
            + T::from_f64(0.4305) * r / (r + T::from_f64(3305.0))),
    )
}
