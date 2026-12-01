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

/// The Reynolds number solving the Ergun minimum-fluidization balance:
/// `Ar = 150 (1-e) Re / (p^2 e^3) + 1.75 Re^2 / (p e^3)`.
///
/// `ar` must be finite and at least zero, `voidage` finite in `(0, 1)`, and
/// `sphericity` finite in `(0, 1]`. Uses the stable quadratic root in the module doc.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with the first invalid argument's name, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds;
/// // At e = 0.5 and p = 1, Re = 1 balances Ar = 600 + 14.
/// let re = ergun_minimum_fluidization_reynolds(614.0_f64, 0.5, 1.0).unwrap();
/// assert!((re - 1.0).abs() < 1e-14);
/// ```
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

/// The Wen-Yu fit `Re = sqrt(33.7^2 + 0.0408 Ar) - 33.7`, evaluated without subtraction.
///
/// `ar` must be finite and at least zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"` for an invalid input, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds;
/// let re = wen_yu_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0006 && re < 0.00061);
/// ```
pub fn wen_yu_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, T::from_f64(33.7), T::from_f64(0.0408))
}

/// The Chitester fit `Re = sqrt(28.7^2 + 0.0494 Ar) - 28.7`, evaluated without subtraction.
///
/// `ar` must be finite and at least zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"` for an invalid input, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds;
/// let re = chitester_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.00086 && re < 0.00087);
/// ```
pub fn chitester_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, T::from_f64(28.7), T::from_f64(0.0494))
}

/// The Grace fit `Re = sqrt(27.2^2 + 0.0408 Ar) - 27.2`, evaluated without subtraction.
///
/// `ar` must be finite and at least zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"` for an invalid input, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds;
/// let re = grace_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.00074 && re < 0.00076);
/// ```
pub fn grace_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, T::from_f64(27.2), T::from_f64(0.0408))
}

fn fit<T: Float>(ar: T, c1: T, c2: T) -> Result<T, Error> {
    check_non_negative("ar", ar)?;
    value(c2 * ar / ((c1 * c1 + c2 * ar).sqrt() + c1))
}

/// The Richardson fit `Re = sqrt(25.7^2 + 0.0365 Ar) - 25.7`, evaluated without subtraction.
///
/// `ar` must be finite and at least zero. Coefficients are commonly quoted forms;
/// the source paper has not been read (see `spec/fluidization_more.yaml`).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"` for an invalid input, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds;
/// let re = richardson_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
pub fn richardson_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, T::from_f64(25.7), T::from_f64(0.0365))
}

/// The Saxena-Vogel fit `Re = sqrt(25.28^2 + 0.0571 Ar) - 25.28`, evaluated without subtraction.
///
/// `ar` must be finite and at least zero. Coefficients are commonly quoted forms;
/// the source paper has not been read (see `spec/fluidization_more.yaml`).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"` for an invalid input, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds;
/// let re = saxena_vogel_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
pub fn saxena_vogel_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, T::from_f64(25.28), T::from_f64(0.0571))
}

/// The Babu et al. fit `Re = sqrt(25.25^2 + 0.0651 Ar) - 25.25`, evaluated without subtraction.
///
/// `ar` must be finite and at least zero. Coefficients are commonly quoted forms;
/// the source paper has not been read (see `spec/fluidization_more.yaml`).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"` for an invalid input, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds;
/// let re = babu_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
pub fn babu_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, T::from_f64(25.25), T::from_f64(0.0651))
}

/// The Thonglimp et al. fit `Re = sqrt(31.6^2 + 0.0425 Ar) - 31.6`, evaluated without subtraction.
///
/// `ar` must be finite and at least zero. Coefficients are commonly quoted forms;
/// the source paper has not been read (see `spec/fluidization_more.yaml`).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"ar"` for an invalid input, or
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds;
/// let re = thonglimp_minimum_fluidization_reynolds(1.0_f64).unwrap();
/// assert!(re > 0.0 && re < 0.002);
/// ```
pub fn thonglimp_minimum_fluidization_reynolds<T: Float>(ar: T) -> Result<T, Error> {
    fit(ar, T::from_f64(31.6), T::from_f64(0.0425))
}
