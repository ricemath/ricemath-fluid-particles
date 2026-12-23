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
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const KTA_VOIDAGE_MIN: f64 = 0.36;
/// The upper end of the stated voidage range of [`kta_pressure_gradient`].
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const KTA_VOIDAGE_MAX: f64 = 0.42;
/// The lower end of the stated packed-bed Reynolds number range of [`kta_pressure_gradient`].
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const KTA_RE_MIN: f64 = 1.0;
/// The upper end of the stated packed-bed Reynolds number range of [`kta_pressure_gradient`].
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const KTA_RE_MAX: f64 = 1e5;
/// The upper end of the stated packed-bed Reynolds number range of
/// [`kozeny_carman_pressure_gradient`].
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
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

/// Tells you how much pressure you lose for each metre of a packed bed. Use it to size a pump or a column.
///
/// The Ergun pressure gradient of a packed bed,
/// `(m / e3) * (v / d) * (150 mu m / d + 1.75 rho v)` with `m = 1 - voidage` and
/// `e3 = voidage^3`.
///
/// # Usage
///
/// Use for viscous and inertial packed-bed pressure drop; use
/// [`kozeny_carman_pressure_gradient`] for the viscous-only alternative.
/// `diameter` (m), `rho_fluid` (kg/m^3), and dynamic viscosity `mu` (Pa s) are finite and > 0.
/// `voidage` is finite in `(0, 1)`; superficial `velocity` (m/s) is finite and >= 0.
/// Use consistent units; the result is pressure drop per bed length (SI: Pa/m).
/// Ergun has no stated Reynolds limit here. Use superficial, not interstitial, velocity;
/// for a non-sphere, diameter is sphericity times equal-volume sphere diameter.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"velocity"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::ergun_pressure_gradient;
/// // diameter 1/512, voidage 1/2, velocity 1/64, density 1024, viscosity 1/1024.
/// assert_eq!(
///     ergun_pressure_gradient(
///         1.0 / 512.0,
///         0.5,
///         1.0 / 64.0,
///         1024.0,
///         1.0 / 1024.0,
///     ),
///     Ok(2096.0)
/// );
/// ```
///
/// # How it fits
///
/// The inverse is [`crate::ergun_superficial_velocity`]. For other correlations, see [`crate::kta_pressure_gradient`] and [`crate::kozeny_carman_pressure_gradient`]. The Reynolds number of the bed is in [`crate::packed_bed_reynolds_number`].
/// The method is described in the article [Ergun equation](https://en.wikipedia.org/wiki/Ergun_equation).
///
/// # See also
///
/// [`ergun_superficial_velocity`] inverts this relation; [`kta_pressure_gradient`] is a
/// pebble-bed alternative; [`kozeny_carman_pressure_gradient`] keeps only viscous resistance.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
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

/// Tells you the pressure loss for each metre of a packed bed, with the KTA rule. Use it for beds with a voidage in a narrow band.
///
/// The KTA pressure gradient of a pebble bed,
/// `(160 / Re' + 3 Re'^-0.1) * (m / e3) * rho * v * (v / d)`.
///
/// # Usage
///
/// Use for pebble-bed pressure drop within KTA's range; use
/// [`ergun_pressure_gradient`] for a bed outside that stated range.
/// `diameter` (m), `rho_fluid` (kg/m^3), and dynamic viscosity `mu` (Pa s) are finite and > 0.
/// `voidage` is finite in `[0.36, 0.42]`; superficial `velocity` (m/s) is finite and >= 0,
/// with packed-bed Reynolds number in `[1, 1e5]`. Zero flow is outside this range.
/// Use consistent units; the result is pressure drop per length (SI: Pa/m).
/// Use superficial velocity and the packed-bed Reynolds number, not the particle number.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"velocity"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::OutOfRange`] `"voidage"` or `"velocity"` outside
/// the stated range; [`Error::NoValue`] when `Re'` or the gradient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::kta_pressure_gradient;
/// // SI units: Re' = 1 for this slow superficial flow.
/// let gradient = kta_pressure_gradient(
///     1.0_f64 / 512.0, 0.375, 5.0 / 16_384.0, 1024.0, 1.0 / 1024.0,
/// ).unwrap();
/// let exact = 20_375.0 / 216.0;
/// assert!((gradient - exact).abs() <= 16.0 * f64::EPSILON * exact);
/// ```
///
/// # How it fits
///
/// Compare with [`crate::ergun_pressure_gradient`], which has no range limit, and [`crate::kozeny_carman_pressure_gradient`] for slow flow. It uses [`crate::packed_bed_reynolds_number`] to check the range.
/// The method is described in the article [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop).
///
/// # See also
///
/// [`ergun_pressure_gradient`] has no stated Reynolds limit here;
/// [`kozeny_carman_pressure_gradient`] applies to viscous flow;
/// [`packed_bed_reynolds_number`] checks the Reynolds-number convention.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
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

/// Tells you the pressure loss for each metre of a packed bed when the flow is slow.
///
/// The Kozeny-Carman pressure gradient, the viscous Ergun term with 180 in place of 150:
/// `(m / e3) * (v / d) * (180 mu m / d)`.
///
/// # Usage
///
/// Use for viscous packed-bed pressure drop; use [`ergun_pressure_gradient`] to include inertia.
/// `diameter` (m), `rho_fluid` (kg/m^3), and dynamic viscosity `mu` (Pa s) are finite and > 0.
/// `voidage` is finite in `(0, 1)`; superficial `velocity` (m/s) is finite and >= 0.
/// The packed-bed Reynolds number must be <= 10; zero velocity gives zero gradient.
/// Use consistent units; the result is pressure drop per length (SI: Pa/m).
/// Use superficial, not interstitial, velocity; for a non-sphere, diameter is sphericity
/// times equal-volume sphere diameter.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"velocity"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::OutOfRange`] `"velocity"` when `Re'` is above
/// [`KOZENY_CARMAN_RE_MAX`]; [`Error::NoValue`] when `Re'` or the gradient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::kozeny_carman_pressure_gradient;
/// // Re' = 8, inside the stated range. The gradient is 180.
/// assert_eq!(
///     kozeny_carman_pressure_gradient(
///         1.0 / 512.0,
///         0.5,
///         1.0 / 512.0,
///         1024.0,
///         1.0 / 1024.0,
///     ),
///     Ok(180.0)
/// );
/// ```
///
/// # How it fits
///
/// For faster flow, use [`crate::ergun_pressure_gradient`], which adds the inertial term. The range is checked with [`crate::packed_bed_reynolds_number`].
/// The method is described in the article [Kozeny-Carman equation](https://en.wikipedia.org/wiki/Kozeny%E2%80%93Carman_equation).
///
/// # See also
///
/// [`ergun_pressure_gradient`] also includes inertia; [`kta_pressure_gradient`] is a
/// pebble-bed alternative; [`packed_bed_reynolds_number`] computes the range parameter.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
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

/// Tells you how fast the fluid can flow through a packed bed for a pressure loss that you allow.
///
/// The superficial velocity from an Ergun pressure gradient: the stable positive root
/// `2 (G / b) / (1 + sqrt(1 + q))`.
///
/// # Usage
///
/// Use to invert an Ergun pressure drop; use [`ergun_pressure_gradient`] for the forward relation.
/// `diameter` (m), `rho_fluid` (kg/m^3), and dynamic viscosity `mu` (Pa s) are finite and > 0.
/// `voidage` is finite in `(0, 1)`; pressure gradient `gradient` (Pa/m) is finite and >= 0.
/// Use consistent units; the result is superficial velocity (SI: m/s), with zero at zero gradient.
/// Supply pressure drop per length, not total drop; this is not interstitial velocity.
/// For a non-sphere, diameter is sphericity times equal-volume sphere diameter.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"voidage"`, `"gradient"`, `"rho_fluid"` or `"mu"`
/// for an input outside its domain; [`Error::NoValue`] when the velocity is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::ergun_superficial_velocity;
/// // SI units: pressure drop per metre for a bed of roughly 2 mm particles.
/// let velocity = ergun_superficial_velocity(
///     1.0_f64 / 512.0, 0.5, 2096.0, 1024.0, 1.0 / 1024.0,
/// ).unwrap();
/// assert!((velocity - 1.0 / 64.0).abs() <= 16.0 * f64::EPSILON / 64.0);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`crate::ergun_pressure_gradient`]. Use the result in [`crate::packed_bed_reynolds_number`] to see the flow regime.
/// The method is described in the article [Quadratic equation](https://en.wikipedia.org/wiki/Quadratic_equation).
///
/// # See also
///
/// [`ergun_pressure_gradient`] is the forward relation;
/// [`crate::expanded_bed_voidage`] instead infers the voidage of an expanded bed.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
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
