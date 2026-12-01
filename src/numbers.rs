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

use crate::error::{Error, check_finite, check_open_unit, check_positive, value};
use crate::float::Float;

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
/// # See also
///
/// [`packed_bed_reynolds_number`] includes bed voidage; [`archimedes_number`] uses buoyancy;
/// [`crate::drag_coefficient`] accepts the particle Reynolds number.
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
/// # See also
///
/// [`particle_reynolds_number`] omits voidage; [`crate::kta_pressure_gradient`] and
/// [`crate::kozeny_carman_pressure_gradient`] enforce limits on the bed Reynolds number.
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
/// # See also
///
/// [`particle_reynolds_number`] uses velocity; [`crate::terminal_reynolds_number`] solves from Ar;
/// [`crate::wen_yu_minimum_fluidization_reynolds`] estimates fluidization Re from Ar.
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

#[cfg(test)]
mod tests {
    use super::{archimedes_number, packed_bed_reynolds_number, particle_reynolds_number};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn sign_of_the_velocity_and_equal_densities() {
        let a = particle_reynolds_number(-0.2_f64, 1e-3, 998.0, 1e-3).unwrap();
        let b = particle_reynolds_number(0.2_f64, 1e-3, 998.0, 1e-3).unwrap();
        assert_eq!(a.to_bits(), b.to_bits());
        let z = archimedes_number(1e-3_f32, 1000.0, 1000.0, 1e-3, 9.81).unwrap();
        assert_eq!(z.to_bits(), 0);
        let up = archimedes_number(1e-3_f64, 1.2, 1000.0, 1e-3, 9.81).unwrap();
        let down = archimedes_number(1e-3_f64, 1998.8, 1000.0, 1e-3, 9.81).unwrap();
        assert!(Float::abs(up - down) <= 1e-12 * down);
    }

    #[test]
    fn packed_bed_number_is_the_particle_number_over_one_minus_voidage() {
        let re = particle_reynolds_number(0.3_f64, 5e-3, 1.2, 1.8e-5).unwrap();
        let rb = packed_bed_reynolds_number(0.3_f64, 5e-3, 1.2, 1.8e-5, 0.4).unwrap();
        assert!(Float::abs(rb - re / 0.6) <= 4.0 * f64::EPSILON * rb);
    }

    #[test]
    fn errors_in_argument_order() {
        assert!(matches!(
            particle_reynolds_number(f64::NAN, -1.0, 0.0, 0.0),
            Err(Error::InvalidInput {
                name: "velocity",
                ..
            })
        ));
        assert!(matches!(
            packed_bed_reynolds_number(1.0_f32, 1.0, 1.0, 1.0, 1.0),
            Err(Error::InvalidInput {
                name: "voidage",
                ..
            })
        ));
        assert!(matches!(
            archimedes_number(1.0_f64, 2.0, 1.0, 1.0, 0.0),
            Err(Error::InvalidInput { name: "g", .. })
        ));
        assert!(matches!(
            archimedes_number(1e30_f32, 3000.0, 1000.0, 1e-3, 9.81),
            Err(Error::NoValue { .. })
        ));
    }
}
