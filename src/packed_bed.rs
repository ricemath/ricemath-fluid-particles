//! The pressure gradient of a fluid through a packed bed (Ergun, KTA, Kozeny-Carman) and the
//! superficial velocity from the Ergun gradient.
//!
//! Row: `PACKED-BED-PRESSURE-DROP`. Spec: `spec/packed_bed.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`.
//!
//! `diameter` is the particle diameter (for a non-spherical particle, the sphericity times the
//! diameter of the sphere of the same volume), `voidage` the void fraction, `velocity` the
//! superficial velocity and `gradient` the pressure drop per length of bed (`dP / L`). Units:
//! any consistent set.
//!
//! ```text
//! m = 1 - voidage,  e3 = voidage * voidage * voidage,  v = velocity,  d = diameter
//! Ergun:          (m / e3) * (v / d) * (150 * mu * m / d + 1.75 * rho * v)
//! KTA:            psi = 160 / Re' + 3 * Re'^-0.1
//!                 psi * (m / e3) * (rho * v) * (v / d)
//! Kozeny-Carman:  (m / e3) * (v / d) * (180 * mu * m / d)
//! Ergun inverse:  b = 150 * mu * m * m / (e3 * d * d)
//!                 q = (7 * rho * d / (150 * mu * m)) * (G / b)
//!                 v = 2 * (G / b) / (1 + sqrt(1 + q))
//! ```
//!
//! `Re'` is [`crate::numbers::packed_bed_reynolds_number`]. KTA states `voidage` from
//! [`KTA_VOIDAGE_MIN`] to [`KTA_VOIDAGE_MAX`] and `Re'` from [`KTA_RE_MIN`] to [`KTA_RE_MAX`].
//! Kozeny-Carman states `Re'` at most [`KOZENY_CARMAN_RE_MAX`]. Ergun has no range. The inverse
//! is the positive root of `a v^2 + b v = G` with `b` taken out: a small gradient does not
//! cancel, and `b` is never squared (design point C7 of `PLAN.md`). Coefficients go through
//! `T::from_f64`. Checks run in argument order, then the range. Each result goes through
//! `crate::error::value`.

use crate::error::{Error, check_non_negative, check_open_unit, check_positive, value};
use crate::float::Float;
use crate::numbers::packed_bed_reynolds_number;

/// The lower end of the stated voidage range of [`kta_pressure_gradient`].
pub const KTA_VOIDAGE_MIN: f64 = 0.36;
/// The upper end of the stated voidage range of [`kta_pressure_gradient`].
pub const KTA_VOIDAGE_MAX: f64 = 0.42;
/// The lower end of the stated packed-bed Reynolds number range of [`kta_pressure_gradient`].
pub const KTA_RE_MIN: f64 = 1.0;
/// The upper end of the stated packed-bed Reynolds number range of [`kta_pressure_gradient`].
pub const KTA_RE_MAX: f64 = 1e5;
/// The upper end of the stated packed-bed Reynolds number range of
/// [`kozeny_carman_pressure_gradient`].
pub const KOZENY_CARMAN_RE_MAX: f64 = 10.0;

/// Checks `diameter`, `voidage`, `flow` (`flow_name`), `rho_fluid` and `mu`, in that order.
fn check_inputs<T: Float>(
    diameter: T,
    voidage: T,
    flow: T,
    rho_fluid: T,
    mu: T,
    flow_name: &'static str,
) -> Result<(), Error> {
    check_positive("diameter", diameter)?;
    check_open_unit("voidage", voidage)?;
    check_non_negative(flow_name, flow)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)
}

/// KTA range: `voidage` first, then `Re'` (design point C4). Returns `Re'` when it is inside.
fn kta_reynolds<T: Float>(
    diameter: T,
    voidage: T,
    velocity: T,
    rho_fluid: T,
    mu: T,
) -> Result<T, Error> {
    if voidage < T::from_f64(KTA_VOIDAGE_MIN) || voidage > T::from_f64(KTA_VOIDAGE_MAX) {
        return Err(Error::OutOfRange {
            name: "voidage",
            reason: "outside the stated range of the KTA correlation",
        });
    }
    let re = packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)?;
    if re < T::from_f64(KTA_RE_MIN) || re > T::from_f64(KTA_RE_MAX) {
        return Err(Error::OutOfRange {
            name: "velocity",
            reason: "the packed-bed Reynolds number is outside the stated range of the KTA correlation",
        });
    }
    Ok(re)
}

/// Kozeny-Carman range: `Re'` at most [`KOZENY_CARMAN_RE_MAX`].
fn check_kozeny_range<T: Float>(
    diameter: T,
    voidage: T,
    velocity: T,
    rho_fluid: T,
    mu: T,
) -> Result<(), Error> {
    let re = packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)?;
    if re > T::from_f64(KOZENY_CARMAN_RE_MAX) {
        return Err(Error::OutOfRange {
            name: "velocity",
            reason: "the packed-bed Reynolds number is above the stated range of the Kozeny-Carman correlation",
        });
    }
    Ok(())
}

/// The Ergun pressure gradient of a packed bed,
/// `(m / e3) * (v / d) * (150 mu m / d + 1.75 rho v)` with `m = 1 - voidage` and
/// `e3 = voidage^3`.
///
/// `diameter`, `rho_fluid` and `mu` are finite and greater than 0. `voidage` is finite,
/// greater than 0 and less than 1. `velocity` (superficial) is finite and at least 0. Ergun
/// has no stated range. Computed as in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"velocity"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// // diameter 1/512, voidage 1/2, velocity 1/64, density 1024, viscosity 1/1024.
/// assert_eq!(
///     ricemath_fluid_particles::packed_bed::ergun_pressure_gradient(
///         1.0 / 512.0,
///         0.5,
///         1.0 / 64.0,
///         1024.0,
///         1.0 / 1024.0,
///     ),
///     Ok(2096.0)
/// );
/// ```
pub fn ergun_pressure_gradient<T: Float>(
    diameter: T,
    voidage: T,
    velocity: T,
    rho_fluid: T,
    mu: T,
) -> Result<T, Error> {
    check_inputs(diameter, voidage, velocity, rho_fluid, mu, "velocity")?;
    let m = T::ONE - voidage;
    let e3 = voidage * voidage * voidage;
    let viscous = T::from_f64(150.0) * mu * m / diameter;
    let inertial = T::from_f64(1.75) * rho_fluid * velocity;
    value((m / e3) * (velocity / diameter) * (viscous + inertial))
}

/// The KTA pressure gradient of a pebble bed,
/// `(160 / Re' + 3 Re'^-0.1) * (m / e3) * rho * v * (v / d)`.
///
/// Inputs as in [`ergun_pressure_gradient`]. `voidage` must lie from [`KTA_VOIDAGE_MIN`] to
/// [`KTA_VOIDAGE_MAX`], and the packed-bed Reynolds number `Re'` from [`KTA_RE_MIN`] to
/// [`KTA_RE_MAX`]. The range is checked after the input checks, `voidage`
/// first, then `Re'` from [`packed_bed_reynolds_number`]. Computed as in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"velocity"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::OutOfRange`] `"voidage"` or `"velocity"` outside
/// the stated range; [`Error::NoValue`] when `Re'` or the gradient is not finite.
///
/// # Example
///
/// ```
/// // Re' = 1 exactly, so psi = 163 and the gradient is 20375/27.
/// let g = ricemath_fluid_particles::packed_bed::kta_pressure_gradient(
///     1.0_f64, 0.375, 0.625, 1.0, 1.0,
/// )
/// .unwrap();
/// let exact = 20_375.0 / 27.0;
/// assert!((g - exact).abs() <= 8.0 * f64::EPSILON * exact);
/// ```
pub fn kta_pressure_gradient<T: Float>(
    diameter: T,
    voidage: T,
    velocity: T,
    rho_fluid: T,
    mu: T,
) -> Result<T, Error> {
    check_inputs(diameter, voidage, velocity, rho_fluid, mu, "velocity")?;
    let re = kta_reynolds(diameter, voidage, velocity, rho_fluid, mu)?;
    let m = T::ONE - voidage;
    let e3 = voidage * voidage * voidage;
    let psi = T::from_f64(160.0) / re + T::from_f64(3.0) * re.powf(T::from_f64(-0.1));
    value(psi * (m / e3) * (rho_fluid * velocity) * (velocity / diameter))
}

/// The Kozeny-Carman pressure gradient, the viscous Ergun term with 180 in place of 150:
/// `(m / e3) * (v / d) * (180 mu m / d)`.
///
/// Inputs as in [`ergun_pressure_gradient`]. The packed-bed Reynolds number must be at most
/// [`KOZENY_CARMAN_RE_MAX`] ([`Error::OutOfRange`] `"velocity"`), checked after the input
/// checks through [`packed_bed_reynolds_number`]. Computed as in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"velocity"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::OutOfRange`] `"velocity"` when `Re'` is above
/// [`KOZENY_CARMAN_RE_MAX`]; [`Error::NoValue`] when `Re'` or the gradient is not finite.
///
/// # Example
///
/// ```
/// // Re' = 8, inside the stated range. The gradient is 180.
/// assert_eq!(
///     ricemath_fluid_particles::packed_bed::kozeny_carman_pressure_gradient(
///         1.0 / 512.0,
///         0.5,
///         1.0 / 512.0,
///         1024.0,
///         1.0 / 1024.0,
///     ),
///     Ok(180.0)
/// );
/// ```
pub fn kozeny_carman_pressure_gradient<T: Float>(
    diameter: T,
    voidage: T,
    velocity: T,
    rho_fluid: T,
    mu: T,
) -> Result<T, Error> {
    check_inputs(diameter, voidage, velocity, rho_fluid, mu, "velocity")?;
    check_kozeny_range(diameter, voidage, velocity, rho_fluid, mu)?;
    let m = T::ONE - voidage;
    let e3 = voidage * voidage * voidage;
    value((m / e3) * (velocity / diameter) * (T::from_f64(180.0) * mu * m / diameter))
}

/// The superficial velocity from an Ergun pressure gradient: the stable positive root
/// `2 (G / b) / (1 + sqrt(1 + q))`.
///
/// `gradient` (`dP / L`) is finite and at least 0. The other inputs are as in
/// [`ergun_pressure_gradient`]. A gradient of 0 gives a velocity of 0. Computed as in the
/// module doc (`b` and `q` factored so a small gradient does not cancel).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"gradient"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::NoValue`] when the velocity is not finite.
///
/// # Example
///
/// ```
/// // 2096 is the Ergun gradient of velocity 1/64 at these inputs (relative bound 1e-12).
/// let v = ricemath_fluid_particles::packed_bed::ergun_superficial_velocity(
///     1.0_f64 / 512.0,
///     0.5,
///     2096.0,
///     1024.0,
///     1.0 / 1024.0,
/// )
/// .unwrap();
/// assert!((v - 1.0 / 64.0).abs() <= 1e-12 * (1.0 / 64.0));
/// assert_eq!(
///     ricemath_fluid_particles::packed_bed::ergun_superficial_velocity(
///         1.0 / 512.0,
///         0.5,
///         0.0,
///         1024.0,
///         1.0 / 1024.0,
///     ),
///     Ok(0.0)
/// );
/// ```
pub fn ergun_superficial_velocity<T: Float>(
    diameter: T,
    voidage: T,
    gradient: T,
    rho_fluid: T,
    mu: T,
) -> Result<T, Error> {
    check_inputs(diameter, voidage, gradient, rho_fluid, mu, "gradient")?;
    let m = T::ONE - voidage;
    let e3 = voidage * voidage * voidage;
    let b = T::from_f64(150.0) * mu * m * m / (e3 * diameter * diameter);
    let q =
        (T::from_f64(7.0) * rho_fluid * diameter / (T::from_f64(150.0) * mu * m)) * (gradient / b);
    value(T::TWO * (gradient / b) / (T::ONE + (T::ONE + q).sqrt()))
}
