//! The dimensionless numbers of a particle in a fluid: the particle Reynolds number, the
//! Reynolds number of a packed bed and the Archimedes number.
//!
//! Row: seed. Spec: `spec/numbers.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `particle_reynolds_number`, `packed_bed_reynolds_number` and
//! `archimedes_number`.
//!
//! ```text
//! particle Reynolds number:   Re  = rho_fluid |velocity| diameter / mu
//! packed bed Reynolds number: Re' = rho_fluid |velocity| diameter / (mu (1 - voidage))
//! Archimedes number:          Ar  = g diameter^3 rho_fluid |rho_particle - rho_fluid| / mu^2
//! ```
//!
//! Units: any consistent set (for example SI: m/s, m, kg/m^3, Pa s, m/s^2). The results have
//! no unit. The Archimedes number uses the absolute density difference: a particle lighter
//! than the fluid (a bubble or a drop that rises) has the same number as a heavier one; the
//! caller knows the direction of the motion.
//!
//! The Archimedes number is computed as `g * diameter * rho_fluid * drho * q * q` with
//! `q = diameter / mu` and `drho = |rho_particle - rho_fluid|`: the power `diameter^3` and the
//! square `mu^2` are never formed, so a small diameter or a small viscosity in `f32` does not
//! underflow or overflow before the result does.

use crate::error::{
    Error, check_finite, check_non_negative, check_open_unit, check_positive, value,
};
use crate::float::Float;

/// Tells you if the flow around a moving particle is smooth or turbulent. You need it before you pick a drag law.
///
/// The particle Reynolds number `rho_fluid |velocity| diameter / mu`.
///
/// # Usage
///
/// Use for an isolated particle or a drag-law input; use
/// [`packed_bed_reynolds_number`] for this crate's bed correlations.
/// `velocity` is finite relative velocity (m/s); its sign is ignored, and zero gives zero.
/// `diameter` (m), `rho_fluid` (kg/m^3), and dynamic viscosity `mu` (Pa s) are finite and > 0.
/// Use one consistent unit set; the result is dimensionless. Do not use kinematic viscosity.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"velocity"`, `"diameter"`, `"rho_fluid"` or `"mu"` for an input
/// outside its domain; [`Error::NoValue`] when the result is above the largest value of the
/// type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::particle_reynolds_number;
/// // Water (1000 kg/m^3, 1e-3 Pa s), a 1 mm particle at 0.1 m/s.
/// let re = particle_reynolds_number(0.1_f64, 1e-3, 1000.0, 1e-3).unwrap();
/// assert!((re - 100.0).abs() <= 16.0 * f64::EPSILON * 100.0);
/// ```
///
/// # How it fits
///
/// Give the result to a drag function such as [`crate::stokes_drag_coefficient`] or [`crate::schiller_naumann_drag_coefficient`]. For a bed of grains, use [`crate::packed_bed_reynolds_number`] instead.
/// The method is described in the article [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number).
///
/// # See also
///
/// [`packed_bed_reynolds_number`] includes bed voidage; [`archimedes_number`] uses buoyancy;
/// [`crate::drag_coefficient`] accepts the particle Reynolds number.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/numbers.md`, section `particle_reynolds_number`.
pub fn particle_reynolds_number<T: Float>(
    velocity: T,
    diameter: T,
    rho_fluid: T,
    mu: T,
) -> Result<T, Error> {
    check_finite("velocity", velocity)?;
    check_positive("diameter", diameter)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    value((rho_fluid * velocity.abs()) * (diameter / mu))
}

/// Tells you if the flow between the grains of a packed bed is smooth or turbulent. Use it for a bed of particles, not for one particle.
///
/// The Reynolds number of a packed bed, `rho_fluid |velocity| diameter / (mu (1 - voidage))`.
///
/// # Usage
///
/// Use for the Reynolds number of this crate's packed-bed correlations; use
/// [`particle_reynolds_number`] for isolated-particle drag.
/// `velocity` is finite superficial velocity (m/s); its sign is ignored.
/// `diameter` (m), `rho_fluid` (kg/m^3), and dynamic viscosity `mu` (Pa s) are finite and > 0.
/// `voidage` is the finite dimensionless fluid fraction in `(0, 1)`; the result is dimensionless.
/// Use consistent units and superficial velocity, not interstitial velocity; voidage 1 is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"velocity"`, `"diameter"`, `"rho_fluid"`, `"mu"` or `"voidage"`
/// for an input outside its domain; [`Error::NoValue`] when the result is above the largest
/// value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::packed_bed_reynolds_number;
/// let re = packed_bed_reynolds_number(0.01_f64, 2e-3, 1000.0, 1e-3, 0.5).unwrap();
/// assert!((re - 40.0).abs() <= 16.0 * f64::EPSILON * 40.0);
/// ```
///
/// # How it fits
///
/// The pressure-drop functions [`crate::kta_pressure_gradient`] and [`crate::kozeny_carman_pressure_gradient`] use this number to check their ranges. For one single particle, use [`crate::particle_reynolds_number`].
/// The method is described in the article [Packed bed](https://en.wikipedia.org/wiki/Packed_bed).
///
/// # See also
///
/// [`particle_reynolds_number`] omits voidage; [`crate::kta_pressure_gradient`] and
/// [`crate::kozeny_carman_pressure_gradient`] enforce limits on the bed Reynolds number.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/numbers.md`, section `packed_bed_reynolds_number`.
pub fn packed_bed_reynolds_number<T: Float>(
    velocity: T,
    diameter: T,
    rho_fluid: T,
    mu: T,
    voidage: T,
) -> Result<T, Error> {
    check_finite("velocity", velocity)?;
    check_positive("diameter", diameter)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    check_open_unit("voidage", voidage)?;
    value((rho_fluid * velocity.abs()) * (diameter / mu) / (T::ONE - voidage))
}

/// Tells you how strongly gravity drives a particle through a fluid, compared with the drag of the fluid. You need it to find the terminal speed.
///
/// The Archimedes number `g diameter^3 rho_fluid |rho_particle - rho_fluid| / mu^2`.
///
/// # Usage
///
/// Use to combine particle and fluid properties for a terminal or fluidization solve;
/// use [`particle_reynolds_number`] when velocity is already known.
/// `diameter` (m), `rho_particle` and `rho_fluid` (kg/m^3), dynamic viscosity `mu` (Pa s),
/// and acceleration `g` (m/s^2) are finite and > 0, in one consistent unit set.
/// The result is dimensionless; equal densities give zero. The density difference is absolute,
/// so the number does not encode rising versus settling. Do not use kinematic viscosity.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"rho_particle"`, `"rho_fluid"`, `"mu"` or `"g"` for
/// an input outside its domain; [`Error::NoValue`] when the result is above the largest value
/// of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::archimedes_number;
/// // A 0.1 mm sand grain (2650 kg/m^3) in water, g = 9.80665 m/s^2.
/// let ar = archimedes_number(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
/// assert!((ar - 16.180_972_5).abs() <= 16.0 * f64::EPSILON * 16.180_972_5);
/// ```
///
/// # How it fits
///
/// Give the result to [`crate::terminal_reynolds_number`] or to the minimum fluidization functions, for example [`crate::wen_yu_minimum_fluidization_reynolds`]. If you already know the speed, use [`crate::particle_reynolds_number`] instead <<cut 1 chars by kit>>
/// The method is described in the article [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number).
///
/// # See also
///
/// [`particle_reynolds_number`] uses velocity; [`crate::terminal_reynolds_number`] solves from Ar;
/// [`crate::wen_yu_minimum_fluidization_reynolds`] estimates fluidization Re from Ar.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/numbers.md`, section `archimedes_number`.
pub fn archimedes_number<T: Float>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    g: T,
) -> Result<T, Error> {
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    check_positive("g", g)?;
    let drho = (rho_particle - rho_fluid).abs();
    let q = diameter / mu;
    value(g * diameter * rho_fluid * drho * q * q)
}

/// Ferguson–Church viscous coefficient.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const FERGUSON_CHURCH_C1: f64 = 18.0;
/// Ferguson–Church inertial coefficient for smooth particles.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const FERGUSON_CHURCH_C2_SMOOTH: f64 = 0.4;
/// Ferguson–Church inertial coefficient for natural particles.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const FERGUSON_CHURCH_C2_NATURAL: f64 = 1.0;
/// Ferguson–Church inertial coefficient for angular particles.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const FERGUSON_CHURCH_C2_ANGULAR: f64 = 1.2;

/// Dimensionless diameter `d (g rho_f |rho_p-rho_f| / mu^2)^(1/3)`.
/// # Usage
/// All inputs are finite and positive in consistent units; equal densities give zero.
/// # Errors
/// [`Error::InvalidInput`] names invalid inputs; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_fluid_particles::numbers::dimensionless_diameter;
/// let value = dimensionless_diameter(1e-3_f64, 2650.0, 1000.0, 1e-3, 9.81).unwrap();
/// assert!(value.is_finite() && value > 0.0);
/// ```
/// # See also
/// [`archimedes_number`], [`dimensionless_velocity`].
/// Precision: scaled products/roots use `f64`, then convert to `T`; checks and density differences use `T`; transcendentals use `libm`.
///
/// # References
///
/// Method: `docs/methods/numbers.md`, section `dimensionless_diameter`.
pub fn dimensionless_diameter<T: Float>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    g: T,
) -> Result<T, Error> {
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    check_positive("g", g)?;
    let d = diameter;
    let drho = (rho_particle - rho_fluid).abs();
    value(scaled(&[d, d, d, g, rho_fluid, drho], &[mu, mu], 3))
}

/// Dimensionless velocity `|v| (rho_f^2 / (g mu |rho_p-rho_f|))^(1/3)`.
/// # Usage
/// Velocity is finite and signed; densities, viscosity and gravity are finite and positive.
/// Use consistent units. Binary scaling precedes `powf(1/3)`; direction is ignored.
/// # Errors
/// Invalid inputs give [`Error::InvalidInput`] with their argument name;
/// equal densities or an unrepresentable result give [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_fluid_particles::numbers::dimensionless_velocity;
/// let value = dimensionless_velocity(-0.1_f64, 2650.0, 1000.0, 1e-3, 9.81).unwrap();
/// assert!(value.is_finite() && value > 0.0);
/// ```
/// # See also
/// [`dimensionless_diameter`], [`ferguson_church_dimensionless_velocity`].
/// Precision: scaled products/roots use `f64`, then convert to `T`; checks and density differences use `T`; transcendentals use `libm`.
///
/// # References
///
/// Method: `docs/methods/numbers.md`, section `dimensionless_velocity`.
pub fn dimensionless_velocity<T: Float>(
    velocity: T,
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    g: T,
) -> Result<T, Error> {
    check_finite("velocity", velocity)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    ch
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 34877 bytes)
