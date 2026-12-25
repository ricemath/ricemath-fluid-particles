//! The Reynolds number at minimum fluidization: from the Ergun equation with the voidage and
//! the sphericity, and by the fits of Wen and Yu, Chitester and others, and Grace.
//!
//! Row `MINIMUM-FLUIDIZATION`. Spec: `spec/fluidization.yaml`.
//! Tests: `tests/fluidization.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn ergun_minimum_fluidization_reynolds<T: Float>(ar: T, voidage: T, sphericity: T) -> Result<T, Error>
//! pub fn wen_yu_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error>
//! pub fn chitester_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error>
//! pub fn grace_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error>
//! ```
//!
//! `ar` is the Archimedes number of the particles (`crate::numbers::archimedes_number`),
//! `voidage` the voidage of the bed at minimum fluidization, `sphericity` the sphericity of
//! the particles. The result is `Re_mf = rho_fluid U_mf d / mu`; the velocity is
//! `Re_mf mu / (rho_fluid d)`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in the order of the arguments (`Error::InvalidInput` with the name): `ar` finite
//! and at least 0; `voidage` finite, greater than 0 and less than 1
//! (`crate::error::check_open_unit`); `sphericity` finite, greater than 0 and at most 1. Each
//! result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`). The Ergun balance at minimum fluidization is
//! `Ar = 150 (1 - e) / (p^2 e^3) Re + 1.75 / (p e^3) Re^2` (`e` the voidage, `p` the
//! sphericity); each fit is `Re = sqrt(c1^2 + c2 Ar) - c1`:
//!
//! ```text
//! Ergun:     m = 1 - e;  b = 150 * m / (p * p * e * e * e);
//!            q = (7 * p / (150 * m)) * (ar / b);   Re = 2 * (ar / b) / (1 + sqrt(1 + q))
//! fits:      Re = c2 * ar / (sqrt(c1 * c1 + c2 * ar) + c1)
//!            Wen-Yu:    c1 = 33.7, c2 = 0.0408
//!            Chitester: c1 = 28.7, c2 = 0.0494
//!            Grace:     c1 = 27.2, c2 = 0.0408
//! ```
//!
//! Both forms have no cancellation at a small `ar` (the textbook `sqrt(c1^2 + c2 Ar) - c1`
//! cancels: the fixture rows at `ar = 1e-3` reject it).

use crate::error::{Error, check_non_negative, check_open_unit, check_positive, value};
use crate::float::Float;

/// Wen-Yu inertial-limit minimum-fluidization voidage.
///
/// Returns `e = (1.75 * 0.0408 / sphericity)^(1/3)`, a physical bed voidage only when `0 < e < 1`,
/// that is `sphericity > 0.0714` (mathematically). The algebraic formula is defined for every
/// `sphericity > 0`, but a result `e >= 1` is not a bed voidage, so it is rejected with
/// `OutOfRange` named `sphericity` and is never clamped. The test is on the result in the caller
/// type `T`, so typed rounding at the boundary that gives exactly 1 is rejected too.
///
/// # Usage
/// `sphericity` is dimensionless, finite and in `(0, 1]`; the result is dimensionless.
/// # Errors
/// Returns `InvalidInput` named `sphericity`, `OutOfRange` named `sphericity` if the result is
/// not below 1 (not a physical voidage, an overflow of the fit included), or `NoValue` if the
/// result is not finite.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::wen_yu_voidage_inertial;
/// assert!(wen_yu_voidage_inertial(1.0_f64).unwrap() > 0.4);
/// ```
/// # See also
/// [`wen_yu_voidage_viscous`] and [`wen_yu_minimum_fluidization_reynolds`].
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `wen_yu_voidage_inertial`.
///
/// - Wen, C. Y.; Yu, Y. H. (1966), A generalized method for predicting the minimum fluidization velocity. `AIChE` Journal 12(3), 610-612. Role: constants. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn wen_yu_voidage_inertial<T: Float>(sphericity: T) -> Result<T, Error> {
    check_sphericity(sphericity)?;
    // D45: empirical evaluation in f64, one rounding to T at the result.
    let e = libm::pow(1.75 * 0.0408 / sphericity.to_f64(), 1.0 / 3.0);
    let e = T::from_f64(e);
    // The range test comes first: a tiny sphericity overflows the fit to infinity, which is a
    // voidage of 1 or more and not a missing value.
    if e >= T::ONE {
        return Err(Error::OutOfRange {
            name: "sphericity",
            reason: "the inertial fit gives a voidage of 1 or more below a sphericity of about 0.0714",
        });
    }
    value(e)
}

/// Wen-Yu viscous-limit minimum-fluidization voidage, solved by bisection.
///
/// # Usage
/// `sphericity` is dimensionless, finite and in `(0, 1]`; the result is dimensionless.
/// # Errors
/// Returns `InvalidInput` named `sphericity`, or `NoValue` if the result is not finite.
/// The fixed 128-step bisection does not separately check physical admissibility
/// or convergence; for very small sphericity the rounded result can be 1.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous;
/// let e = wen_yu_voidage_viscous(1.0_f64).unwrap();
/// assert!(e > 0.38 && e < 0.39);
/// ```
/// # See also
/// [`wen_yu_voidage_inertial`] and [`wen_yu_minimum_fluidization_reynolds`].
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `wen_yu_voidage_viscous`.
///
/// - Wen, C. Y.; Yu, Y. H. (1966), A generalized method for predicting the minimum fluidization velocity. `AIChE` Journal 12(3), 610-612. Role: constants. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn wen_yu_voidage_viscous<T: Float>(sphericity: T) -> Result<T, Error> {
    check_sphericity(sphericity)?;
    let p2 = sphericity * sphericity;
    let rhs = T::from_f64(2.0 * 33.7 / 0.0408) * p2;
    let mut lo = T::ZERO;
    let mut hi = T::ONE;
    for _ in 0..128 {
        let mid = (lo + hi) * T::HALF;
        if T::from_f64(150.0) * (T::ONE - mid) < rhs * mid * mid * mid {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    value((lo + hi) * T::HALF)
}

/// Pressure drop across a fluidized bed.
///
/// # Usage
/// Height (m), both densities (kg/m^3), and gravity (m/s^2) are finite and positive;
/// particle density must exceed fluid density. Voidage is dimensionless in `(0, 1)`.
/// Use consistent units; the result is pressure drop (Pa in SI), not pressure gradient.
/// # Errors
/// Returns `InvalidInput` for invalid inputs, or `NoValue` if the computed drop is not finite.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::fluidized_bed_pressure_drop;
/// assert_eq!(fluidized_bed_pressure_drop(1.0_f64, 0.5, 2000.0, 1000.0, 10.0), Ok(5000.0));
/// ```
/// # See also
/// [`bed_height_at_voidage`].
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `fluidized_bed_pressure_drop`.
///
/// The derived is written out in the method section.
pub fn fluidized_bed_pressure_drop<T: Float>(
    height: T,
    voidage: T,
    rho_particle: T,
    rho_fluid: T,
    g: T,
) -> Result<T, Error> {
    check_positive("height", height)?;
    check_open_unit("voidage", voidage)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("g", g)?;
    if rho_particle <= rho_fluid {
        return Err(Error::InvalidInput {
            name: "rho_particle",
            reason: "must exceed rho_fluid",
        });
    }
    value(height * (T::ONE - voidage) * (rho_particle - rho_fluid) * g)
}

/// Bed height after expansion from one voidage to another.
///
/// # Usage
/// Both dimensionless voidages are finite in `(0, 1)`; `height0` is finite and positive.
/// The result has the same length unit as `height0` (for example m); solids volume is conserved.
/// # Errors
/// Returns `InvalidInput` for invalid inputs, or `NoValue` if the height is not finite.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::bed_height_at_voidage;
/// assert_eq!(bed_height_at_voidage(2.0_f64, 0.4, 0.4), Ok(2.0));
/// ```
/// # See also
/// [`fluidized_bed_pressure_drop`].
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `bed_height_at_voidage`.
///
/// The derived is written out in the method section.
pub fn bed_height_at_voidage<T: Float>(height0: T, voidage0: T, voidage: T) -> Result<T, Error> {
    check_positive("height0", height0)?;
    check_open_unit("voidage0", voidage0)?;
    check_open_unit("voidage", voidage)?;
    value(height0 * (T::ONE - voidage0) / (T::ONE - voidage))
}

fn check_sphericity<T: Float>(sphericity: T) -> Result<(), Error> {
    check_positive("sphericity", sphericity)?;
    if sphericity > T::ONE {
        return Err(Error::InvalidInput {
            name: "sphericity",
            reason: "must be at most 1",
        });
    }
    Ok(())
}

/// Tells you at which flow the bed starts to float, when you know the grain shape and the bed voidage.
///
/// The Reynolds number solving the Ergun minimum-fluidization balance:
/// `Ar = 150 (1-e) Re / (p^2 e^3) + 1.75 Re^2 / (p e^3)`.
///
/// Uses the stable quadratic root in the module doc.
///
/// # Usage
///
/// Use when you know the bed voidage and sphericity. If not, use a fit such as Wen-Yu.
/// `ar` is the Archimedes number from [`archimedes_number`](crate::archimedes_number) (no unit), finite, `>= 0`.
/// `voidage` is the fraction at minimum fluidization, in `(0, 1)`, not a percentage.
/// `sphericity` is in `(0, 1]`. Arguments are checked in order.
/// The result is `Re_mf`, not a velocity: `U_mf = Re_mf mu / (rho_fluid d)`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"ar"`: `ar` is not finite or is negative.
/// - [`Error::InvalidInput`] `"voidage"`: not finite, or not in `(0, 1)`.
/// - [`Error::InvalidInput`] `"sphericity"`: not finite, or not in `(0, 1]`.
/// - [`Error::NoValue`]: the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::ergun_minimum_fluidization_reynolds;
/// // At e = 0.5 and p = 1, Re = 1 balances Ar = 600 + 14.
/// let re = ergun_minimum_fluidization_reynolds(614.0_f64, 0.5, 1.0).unwrap();
/// assert!((re - 1.0).abs() < 1e-14);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Compute `ar` with [`crate::archimedes_number`]. If you do not know the voidage, use a fit that needs only `Ar`: [`crate::wen_yu_minimum_fluidization_reynolds`], [`crate::chitester_minimum_fluidization_reynolds`] or [`crate::grace_minimum_fluidization_reynolds`].
/// The method is described in the article [Fluidization](https://en.wikipedia.org/wiki/Fluidization).
///
/// # See also
///
/// - [`wen_yu_minimum_fluidization_reynolds`]: fit that needs only `ar`.
/// - [`ergun_pressure_gradient`](crate::ergun_pressure_gradient): the Ergun pressure gradient of a bed.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `ergun_minimum_fluidization_reynolds`.
///
/// - Ergun, S. (1952), Fluid flow through packed columns. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn ergun_minimum_fluidization_reynolds<T: Float>(
    ar: T,
    voidage: T,
    sphericity: T,
) -> Result<T, Error> {
    check_non_negative("ar", ar)?;
    check_open_unit("voidage", voidage)?;
    check_positive("sphericity", sphericity)?;
    if sphericity > T::ONE {
        return Err(Error::InvalidInput {
            name: "sphericity",
            reason: "must be at most 1",
        });
    }
    let m = T::ONE - voidage;
    let b = T::from_f64(150.0) * m / (sphericity * sphericity * voidage * voidage * voidage);
    let q = (T::from_f64(7.0) * sphericity / (T::from_f64(150.0) * m)) * (ar / b);
    value(T::TWO * (ar / b) / (T::ONE + (T::ONE + q).sqrt()))
}

/// Tells you at which flow the bed starts to float, with the fit of Wen and Yu. You only need the Archimedes number.
///
/// The Wen-Yu fit `Re = sqrt(33.7^2 + 0.0408 Ar) - 33.7`, evaluated without subtraction.
///
/// # Usage
///
/// Use the Wen-Yu fit when voidage and sphericity are unknown; else use Ergun.
/// `ar` is the Archimedes number from [`archimedes_number`](crate::archimedes_number) (no unit), finite, `>= 0`.
/// Do not pass a particle diameter or a Reynolds number as `ar`.
/// The result is `Re_mf`, not a velocity: `U_mf = Re_mf mu / (rho_fluid d)`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"ar"`: `ar` is NaN, infinite or negative.
/// - [`Error::NoValue`]: the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::wen_yu_minimum_fluidization_reynolds;
/// let ar = 1e4_f64;
/// let re = wen_yu_minimum_fluidization_reynolds(ar).unwrap();
/// let textbook = (33.7_f64 * 33.7 + 0.0408 * ar).sqrt() - 33.7;
/// assert!((re / textbook - 1.0).abs() < 1e-12);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Compute `ar` with [`crate::archimedes_number`]. Other fits with the same input are [`crate::chitester_minimum_fluidization_reynolds`] and [`crate::grace_minimum_fluidization_reynolds`]. If you know the voidage and the sphericity, use [`crate::ergun_minimum_fluidization_reynolds`].
/// The method is described in the article [Fluidization](https://en.wikipedia.org/wiki/Fluidization).
///
/// # See also
///
/// - [`ergun_minimum_fluidization_reynolds`]: uses voidage and sphericity.
/// - [`chitester_minimum_fluidization_reynolds`]: the Chitester constants.
/// - [`grace_minimum_fluidization_reynolds`]: the Grace constants.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `wen_yu_minimum_fluidization_reynolds`.
///
/// - Wen, C. Y.; Yu, Y. H. (1966), A generalized method for predicting the minimum fluidization velocity. `AIChE` Journal 12(3), 610-612. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn wen_yu_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, 33.7, 0.0408)
}

/// Tells you at which flow the bed starts to float, with the fit of Chitester and others. You only need the Archimedes number.
///
/// The Chitester fit `Re = sqrt(28.7^2 + 0.0494 Ar) - 28.7`, evaluated without subtraction.
///
/// # Usage
///
/// Use the Chitester fit when voidage and sphericity are unknown; else use Ergun.
/// `ar` is the Archimedes number from [`archimedes_number`](crate::archimedes_number) (no unit), finite, `>= 0`.
/// Do not pass a particle diameter or a Reynolds number as `ar`.
/// The result is `Re_mf`, not a velocity: `U_mf = Re_mf mu / (rho_fluid d)`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"ar"`: `ar` is NaN, infinite or negative.
/// - [`Error::NoValue`]: the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::chitester_minimum_fluidization_reynolds;
/// let ar = 1e4_f64;
/// let re = chitester_minimum_fluidization_reynolds(ar).unwrap();
/// let textbook = (28.7_f64 * 28.7 + 0.0494 * ar).sqrt() - 28.7;
/// assert!((re / textbook - 1.0).abs() < 1e-12);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Compute `ar` with [`crate::archimedes_number`]. Other fits with the same input are [`crate::wen_yu_minimum_fluidization_reynolds`] and [`crate::grace_minimum_fluidization_reynolds`]. If you know the voidage and the sphericity, use [`crate::ergun_minimum_fluidization_reynolds`].
/// The method is described in the article [Fluidization](https://en.wikipedia.org/wiki/Fluidization).
///
/// # See also
///
/// - [`ergun_minimum_fluidization_reynolds`]: uses voidage and sphericity.
/// - [`wen_yu_minimum_fluidization_reynolds`]: the Wen-Yu constants.
/// - [`grace_minimum_fluidization_reynolds`]: the Grace constants.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `chitester_minimum_fluidization_reynolds`.
///
/// - Chitester, D. C.; Kornosky, R. M.; Fan, L. S.; Danko, J. P. (1984), Characteristics of fluidization at high pressure. Chemical Engineering Science 39(2), 253-261. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn chitester_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, 28.7, 0.0494)
}

/// Tells you at which flow the bed starts to float, with the fit of Grace. You only need the Archimedes number.
///
/// The Grace fit `Re = sqrt(27.2^2 + 0.0408 Ar) - 27.2`, evaluated without subtraction.
///
/// # Usage
///
/// Use the Grace fit when voidage and sphericity are unknown; else use Ergun.
/// `ar` is the Archimedes number from [`archimedes_number`](crate::archimedes_number) (no unit), finite, `>= 0`.
/// Do not pass a particle diameter or a Reynolds number as `ar`.
/// The result is `Re_mf`, not a velocity: `U_mf = Re_mf mu / (rho_fluid d)`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"ar"`: `ar` is NaN, infinite or negative.
/// - [`Error::NoValue`]: the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::grace_minimum_fluidization_reynolds;
/// let ar = 1e4_f64;
/// let re = grace_minimum_fluidization_reynolds(ar).unwrap();
/// let textbook = (27.2_f64 * 27.2 + 0.0408 * ar).sqrt() - 27.2;
/// assert!((re / textbook - 1.0).abs() < 1e-12);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Compute `ar` with [`crate::archimedes_number`]. Other fits with the same input are [`crate::wen_yu_minimum_fluidization_reynolds`] and [`crate::chitester_minimum_fluidization_reynolds`]. If you know the voidage and the sphericity, use [`crate::ergun_minimum_fluidization_reynolds`].
/// The method is described in the article [Fluidization](https://en.wikipedia.org/wiki/Fluidization).
///
/// # See also
///
/// - [`ergun_minimum_fluidization_reynolds`]: uses voidage and sphericity.
/// - [`wen_yu_minimum_fluidization_reynolds`]: the Wen-Yu constants.
/// - [`chitester_minimum_fluidization_reynolds`]: the Chitester constants.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `grace_minimum_fluidization_reynolds`.
///
/// - Grace, J. R. (1982), Handbook of Multiphase Systems. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn grace_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, 27.2, 0.0408)
}

fn fit<T: Float>(ar: T, c1: f64, c2: f64) -> Result<T, Error> {
    check_non_negative("ar", ar)?;
    // D45: empirical evaluation in f64, one rounding to T at the result.
    let a = ar.to_f64();
    value(T::from_f64(c2 * a / (libm::sqrt(c1 * c1 + c2 * a) + c1)))
}

/// The Richardson fit `Re = sqrt(25.7^2 + 0.0365 Ar) - 25.7`, evaluated without subtraction.
///
/// # Usage
///
/// Pass the dimensionless Archimedes number `ar` to estimate the minimum-fluidization
/// Reynolds number. `ar` must be finite and at least zero; zero gives zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"`, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds;
/// let re = richardson_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
///
/// # See also
///
/// [`wen_yu_minimum_fluidization_reynolds`] and [`grace_minimum_fluidization_reynolds`]
/// provide alternative fits; [`ergun_minimum_fluidization_reynolds`] uses bed properties.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `richardson_minimum_fluidization_reynolds`.
///
/// Gap: source not yet in the register; no source text was read.
pub fn richardson_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, 25.7, 0.0365)
}

/// The Saxena-Vogel fit `Re = sqrt(25.28^2 + 0.0571 Ar) - 25.28`, evaluated without subtraction.
///
/// # Usage
///
/// Pass the dimensionless Archimedes number `ar` to estimate the minimum-fluidization
/// Reynolds number. `ar` must be finite and at least zero; zero gives zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"`, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds;
/// let re = saxena_vogel_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
///
/// # See also
///
/// [`wen_yu_minimum_fluidization_reynolds`] and [`grace_minimum_fluidization_reynolds`]
/// provide alternative fits; [`ergun_minimum_fluidization_reynolds`] uses bed properties.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `saxena_vogel_minimum_fluidization_reynolds`.
///
/// Gap: source not yet in the register; no source text was read.
pub fn saxena_vogel_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, 25.28, 0.0571)
}

/// The Babu et al. fit `Re = sqrt(25.25^2 + 0.0651 Ar) - 25.25`, evaluated without subtraction.
///
/// # Usage
///
/// Pass the dimensionless Archimedes number `ar` to estimate the minimum-fluidization
/// Reynolds number. `ar` must be finite and at least zero; zero gives zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"`, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds;
/// let re = babu_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
///
/// # See also
///
/// [`wen_yu_minimum_fluidization_reynolds`] and [`grace_minimum_fluidization_reynolds`]
/// provide alternative fits; [`ergun_minimum_fluidization_reynolds`] uses bed properties.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `babu_minimum_fluidization_reynolds`.
///
/// Gap: source not yet in the register; no source text was read.
pub fn babu_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, 25.25, 0.0651)
}

/// The Thonglimp et al. fit `Re = sqrt(31.6^2 + 0.0425 Ar) - 31.6`, evaluated without subtraction.
///
/// # Usage
///
/// Pass the dimensionless Archimedes number `ar` to estimate the minimum-fluidization
/// Reynolds number. `ar` must be finite and at least zero; zero gives zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"`, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds;
/// let re = thonglimp_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
///
/// # See also
///
/// [`wen_yu_minimum_fluidization_reynolds`] and [`grace_minimum_fluidization_reynolds`]
/// provide alternative fits; [`ergun_minimum_fluidization_reynolds`] uses bed properties.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/fluidization.md`, section `thonglimp_minimum_fluidization_reynolds`.
///
/// Gap: source not yet in the register; no source text was read.
pub fn thonglimp_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, 31.6, 0.0425)
}

use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError, Warning};

type Core<const N: usize> = Result<Pair<N>, UncertainError>;
type Pair<const N: usize> = (Dual<N>, Option<Warning>);

fn inertial_dual(x: [f64; 1]) -> Pair<1> {
    let [p] = Dual::vars(x);
    (p.powf(-1.0).k(1.75 * 0.0408).powf(1.0 / 3.0), None)
}

fn viscous_dual(x: [f64; 1], _sd: [f64; 1], _l: [[f64; 1]; 1], _f: bool) -> Core<1> {
    // Implicit derivative of 150 (1 - e) = k p^2 e^3.
    let p = x.first().copied().unwrap_or(1.0);
    let e = wen_yu_voidage_viscous::<f64>(p).map_err(UncertainError::Plain)?;
    let k = 2.0 * 33.7 / 0.0408;
    let slope = -2.0 * k * p * e * e * e / (150.0 + 3.0 * k * p * p * e * e);
    Ok((Dual { v: e, d: [slope] }, None))
}

fn pressure_drop_dual(x: [f64; 5], sd: [f64; 5], lower: [[f64; 5]; 5], _f: bool) -> Core<5> {
    let names = ["height", "voidage", "rho_particle", "rho_fluid", "g"];
    let [h, e, rp, rf, g] = Dual::vars(x);
    let delta = rp - rf;
    let s = uncertain::std_of(sd, delta.d, lower, names)?;
    let warning = uncertain::near(delta.v, s, 0.0, f64::INFINITY, "rho_particle");
    Ok((h * e.k(-1.0).plus(1.0) * delta * g, warning))
}

fn bed_height_dual(x: [f64; 3]) -> Pair<3> {
    let [h0, e0, e] = Dual::vars(x);
    (h0 * e0.k(-1.0).plus(1.0) / e.k(-1.0).plus(1.0), None)
}

fn ergun_dual(x: [f64; 3]) -> Pair<3> {
    let [ar, e, p] = Dual::vars(x);
    let m = e.k(-1.0).plus(1.0);
    let b = m.k(150.0) / (p * p * e * e * e);
    let ratio = ar / b;
    let q = (p.k(7.0) / m.k(150.0)) * ratio;
    (ratio.k(2.0) / q.plus(1.0).sqrt().plus(1.0), None)
}

fn fit_dual(c1: f64, c2: f64, x: [f64; 1]) -> Pair<1> {
    let [a] = Dual::vars(x);
    let t = a.k(c2);
    (t / t.plus(c1 * c1).sqrt().plus(c1), None)
}
fn wen_yu_fit_dual(x: [f64; 1]) -> Pair<1> {
    fit_dual(33.7, 0.0408, x)
}
fn chitester_fit_dual(x: [f64; 1]) -> Pair<1> {
    fit_dual(28.7, 0.0494, x)
}
fn grace_fit_dual(x: [f64; 1]) -> Pair<1> {
    fit_dual(27.2, 0.0408, x)
}
fn richardson_fit_dual(x: [f64; 1]) -> Pair<1> {
    fit_dual(25.7, 0.0365, x)
}
fn saxena_vogel_fit_dual(x: [f64; 1]) -> Pair<1> {
    fit_dual(25.28, 0.0571, x)
}
fn babu_fit_dual(x: [f64; 1]) -> Pair<1> {
    fit_dual(25.25, 0.0651, x)
}
fn thonglimp_fit_dual(x: [f64; 1]) -> Pair<1> {
    fit_dual(31.6, 0.0425, x)
}

/// The inertial Wen-Yu voidage with measured inputs, in the order of [`wen_yu_voidage_inertial`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::wen_yu_voidage_inertial_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = wen_yu_voidage_inertial_u(m(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`wen_yu_voidage_inertial_propagate`]
///
/// # References
///
/// Same method as `wen_yu_voidage_inertial`; its sources are listed there.
///
/// Gap: same as `wen_yu_voidage_inertial`; the cited work was not read (read: none, locator missing).
pub fn wen_yu_voidage_inertial_u<T: Float>(
    sphericity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [sphericity];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(wen_yu_voidage_inertial_propagation(values, sd, None, false)?.output)
}

/// The inertial Wen-Yu voidage with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::wen_yu_voidage_inertial_propagate;
/// let p = wen_yu_voidage_inertial_propagate([0.5], [0.005], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`wen_yu_voidage_inertial_u`]
///
/// # References
///
/// Same method as `wen_yu_voidage_inertial`; its sources are listed there.
///
/// Gap: same as `wen_yu_voidage_inertial`; the cited work was not read (read: none, locator missing).
pub fn wen_yu_voidage_inertial_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    wen_yu_voidage_inertial_propagation(values, std_dev, correlation, true)
}

fn wen_yu_voidage_inertial_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [sphericity] = values;
    let value = wen_yu_voidage_inertial(sphericity)?;
    let names = ["sphericity"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = inertial_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0714, 1.0)],
        names,
        full,
        x,
    )
}

/// The viscous Wen-Yu voidage with measured inputs, in the order of [`wen_yu_voidage_viscous`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::wen_yu_voidage_viscous_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = wen_yu_voidage_viscous_u(m(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`wen_yu_voidage_viscous_propagate`]
///
/// # References
///
/// Same method as `wen_yu_voidage_viscous`; its sources are listed there.
///
/// Gap: same as `wen_yu_voidage_viscous`; the cited work was not read (read: none, locator missing).
pub fn wen_yu_voidage_viscous_u<T: Float>(
    sphericity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [sphericity];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(wen_yu_voidage_viscous_propagation(values, sd, None, false)?.output)
}

/// The viscous Wen-Yu voidage with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous_propagate;
/// let p = wen_yu_voidage_viscous_propagate([0.5], [0.005], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`wen_yu_voidage_viscous_u`]
///
/// # References
///
/// Same method as `wen_yu_voidage_viscous`; its sources are listed there.
///
/// Gap: same as `wen_yu_voidage_viscous`; the cited work was not read (read: none, locator missing).
pub fn wen_yu_voidage_viscous_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    wen_yu_voidage_viscous_propagation(values, std_dev, correlation, true)
}

fn wen_yu_voidage_viscous_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [sphericity] = values;
    let value = wen_yu_voidage_viscous(sphericity)?;
    let names = ["sphericity"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = viscous_dual(x, sd.map(Float::to_f64), lower, full)?;
    uncertain::assemble(value, sd, dual, lower, extra, [(0.0, 1.0)], names, full, x)
}

/// The fluidized bed pressure drop with measured inputs, in the order of [`fluidized_bed_pressure_drop`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::fluidized_bed_pressure_drop_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = fluidized_bed_pressure_drop_u(m(1.0), m(0.5), m(2000.0), m(1000.0), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`fluidized_bed_pressure_drop_propagate`]
///
/// # References
///
/// Same method as `fluidized_bed_pressure_drop`; its sources are listed there.
pub fn fluidized_bed_pressure_drop_u<T: Float>(
    height: Measured<T>,
    voidage: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [height, voidage, rho_particle, rho_fluid, g];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(fluidized_bed_pressure_drop_propagation(values, sd, None, false)?.output)
}

/// The fluidized bed pressure drop with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::fluidized_bed_pressure_drop_propagate;
/// let p = fluidized_bed_pressure_drop_propagate([1.0, 0.5, 2000.0, 1000.0, 9.81], [0.01, 0.005, 20.0, 10.0, 0.0981], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`fluidized_bed_pressure_drop_u`]
///
/// # References
///
/// Same method as `fluidized_bed_pressure_drop`; its sources are listed there.
pub fn fluidized_bed_pressure_drop_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    fluidized_bed_pressure_drop_propagation(values, std_dev, correlation, true)
}

fn fluidized_bed_pressure_drop_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [height, voidage, rho_particle, rho_fluid, g] = values;
    let value = fluidized_bed_pressure_drop(height, voidage, rho_particle, rho_fluid, g)?;
    let names = ["height", "voidage", "rho_particle", "rho_fluid", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = pressure_drop_dual(x, sd.map(Float::to_f64), lower, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (0.0, f64::INFINITY),
            (0.0, 1.0),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
        ],
        names,
        full,
        x,
    )
}

/// The bed height at a voidage with measured inputs, in the order of [`bed_height_at_voidage`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::bed_height_at_voidage_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = bed_height_at_voidage_u(m(1.0), m(0.4), m(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`bed_height_at_voidage_propagate`]
///
/// # References
///
/// Same method as `bed_height_at_voidage`; its sources are listed there.
pub fn bed_height_at_voidage_u<T: Float>(
    height0: Measured<T>,
    voidage0: Measured<T>,
    voidage: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [height0, voidage0, voidage];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(bed_height_at_voidage_propagation(values, sd, None, false)?.output)
}

/// The bed height at a voidage with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::bed_height_at_voidage_propagate;
/// let p = bed_height_at_voidage_propagate([1.0, 0.4, 0.5], [0.01, 0.004, 0.005], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`bed_height_at_voidage_u`]
///
/// # References
///
/// Same method as `bed_height_at_voidage`; its sources are listed there.
pub fn bed_height_at_voidage_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    bed_height_at_voidage_propagation(values, std_dev, correlation, true)
}

fn bed_height_at_voidage_propagation<T: Float>(
    values: [T; 3],
    sd: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [height0, voidage0, voidage] = values;
    let value = bed_height_at_voidage(height0, voidage0, voidage)?;
    let names = ["height0", "voidage0", "voidage"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = bed_height_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY), (0.0, 1.0), (0.0, 1.0)],
        names,
        full,
        x,
    )
}

/// The Ergun minimum fluidization Reynolds number with measured inputs, in the order of [`ergun_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::ergun_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = ergun_minimum_fluidization_reynolds_u(m(1000.0), m(0.4), m(0.8)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`ergun_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `ergun_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `ergun_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn ergun_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
    voidage: Measured<T>,
    sphericity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar, voidage, sphericity];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(ergun_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Ergun minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds_propagate;
/// let p = ergun_minimum_fluidization_reynolds_propagate([1000.0, 0.4, 0.8], [10.0, 0.004, 0.008], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`ergun_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `ergun_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `ergun_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn ergun_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    ergun_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn ergun_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 3],
    sd: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [ar, voidage, sphericity] = values;
    let value = ergun_minimum_fluidization_reynolds(ar, voidage, sphericity)?;
    let names = ["ar", "voidage", "sphericity"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = ergun_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY), (0.0, 1.0), (0.0, 1.0)],
        names,
        full,
        x,
    )
}

/// The Wen-Yu minimum fluidization Reynolds number with measured inputs, in the order of [`wen_yu_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::wen_yu_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = wen_yu_minimum_fluidization_reynolds_u(m(1000.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`wen_yu_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `wen_yu_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `wen_yu_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn wen_yu_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(wen_yu_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Wen-Yu minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds_propagate;
/// let p = wen_yu_minimum_fluidization_reynolds_propagate([1000.0], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`wen_yu_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `wen_yu_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `wen_yu_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn wen_yu_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    wen_yu_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn wen_yu_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [ar] = values;
    let value = wen_yu_minimum_fluidization_reynolds(ar)?;
    let names = ["ar"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = wen_yu_fit_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Chitester minimum fluidization Reynolds number with measured inputs, in the order of [`chitester_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::chitester_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = chitester_minimum_fluidization_reynolds_u(m(1000.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`chitester_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `chitester_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `chitester_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn chitester_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(chitester_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Chitester minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds_propagate;
/// let p = chitester_minimum_fluidization_reynolds_propagate([1000.0], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`chitester_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `chitester_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `chitester_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn chitester_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    chitester_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn chitester_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [ar] = values;
    let value = chitester_minimum_fluidization_reynolds(ar)?;
    let names = ["ar"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = chitester_fit_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Grace minimum fluidization Reynolds number with measured inputs, in the order of [`grace_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::grace_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = grace_minimum_fluidization_reynolds_u(m(1000.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`grace_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `grace_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `grace_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn grace_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(grace_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Grace minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds_propagate;
/// let p = grace_minimum_fluidization_reynolds_propagate([1000.0], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`grace_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `grace_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `grace_minimum_fluidization_reynolds`; the cited work was not read (read: none, locator missing).
pub fn grace_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    grace_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn grace_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [ar] = values;
    let value = grace_minimum_fluidization_reynolds(ar)?;
    let names = ["ar"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = grace_fit_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Richardson minimum fluidization Reynolds number with measured inputs, in the order of [`richardson_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::richardson_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = richardson_minimum_fluidization_reynolds_u(m(1000.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`richardson_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `richardson_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `richardson_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn richardson_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(richardson_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Richardson minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds_propagate;
/// let p = richardson_minimum_fluidization_reynolds_propagate([1000.0], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`richardson_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `richardson_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `richardson_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn richardson_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    richardson_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn richardson_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [ar] = values;
    let value = richardson_minimum_fluidization_reynolds(ar)?;
    let names = ["ar"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = richardson_fit_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Saxena Vogel minimum fluidization Reynolds number with measured inputs, in the order of [`saxena_vogel_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::saxena_vogel_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = saxena_vogel_minimum_fluidization_reynolds_u(m(1000.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`saxena_vogel_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `saxena_vogel_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `saxena_vogel_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn saxena_vogel_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(saxena_vogel_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Saxena Vogel minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds_propagate;
/// let p = saxena_vogel_minimum_fluidization_reynolds_propagate([1000.0], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`saxena_vogel_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `saxena_vogel_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `saxena_vogel_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn saxena_vogel_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    saxena_vogel_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn saxena_vogel_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [ar] = values;
    let value = saxena_vogel_minimum_fluidization_reynolds(ar)?;
    let names = ["ar"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = saxena_vogel_fit_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Babu minimum fluidization Reynolds number with measured inputs, in the order of [`babu_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::babu_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = babu_minimum_fluidization_reynolds_u(m(1000.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`babu_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `babu_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `babu_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn babu_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(babu_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Babu minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds_propagate;
/// let p = babu_minimum_fluidization_reynolds_propagate([1000.0], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`babu_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `babu_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `babu_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn babu_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    babu_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn babu_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [ar] = values;
    let value = babu_minimum_fluidization_reynolds(ar)?;
    let names = ["ar"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = babu_fit_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}

/// The Thonglimp minimum fluidization Reynolds number with measured inputs, in the order of [`thonglimp_minimum_fluidization_reynolds`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{fluidization::thonglimp_minimum_fluidization_reynolds_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = thonglimp_minimum_fluidization_reynolds_u(m(1000.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`thonglimp_minimum_fluidization_reynolds_propagate`]
///
/// # References
///
/// Same method as `thonglimp_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `thonglimp_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn thonglimp_minimum_fluidization_reynolds_u<T: Float>(
    ar: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [ar];
    let values = inputs.map(Measured::value);
    let sd = inputs.map(Measured::std_dev);
    Ok(thonglimp_minimum_fluidization_reynolds_propagation(values, sd, None, false)?.output)
}

/// The Thonglimp minimum fluidization Reynolds number with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds_propagate;
/// let p = thonglimp_minimum_fluidization_reynolds_propagate([1000.0], [10.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`thonglimp_minimum_fluidization_reynolds_u`]
///
/// # References
///
/// Same method as `thonglimp_minimum_fluidization_reynolds`; its sources are listed there.
///
/// Gap: same as `thonglimp_minimum_fluidization_reynolds`; source not yet in the register; no source text was read.
pub fn thonglimp_minimum_fluidization_reynolds_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    thonglimp_minimum_fluidization_reynolds_propagation(values, std_dev, correlation, true)
}

fn thonglimp_minimum_fluidization_reynolds_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [ar] = values;
    let value = thonglimp_minimum_fluidization_reynolds(ar)?;
    let names = ["ar"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = thonglimp_fit_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, f64::INFINITY)],
        names,
        full,
        x,
    )
}
