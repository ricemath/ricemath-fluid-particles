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
/// `velocity` is the speed of the particle relative to the fluid (finite; the sign is not
/// used), `diameter` the particle diameter, `rho_fluid` the fluid density and `mu` the
/// dynamic viscosity of the fluid (each finite and greater than 0). Computed as
/// `(rho_fluid * |velocity|) * (diameter / mu)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"velocity"`, `"diameter"`, `"rho_fluid"` or `"mu"` for an input
/// outside its domain; [`Error::NoValue`] when the result is above the largest value of the
/// type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::numbers::particle_reynolds_number;
/// // Water (1000 kg/m^3, 1e-3 Pa s), a 1 mm particle at 0.1 m/s.
/// let re = particle_reynolds_number(0.1_f64, 1e-3, 1000.0, 1e-3).unwrap();
/// assert!((re - 100.0).abs() < 1e-12);
/// ```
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
/// `velocity` is the superficial velocity (the volume flow over the empty cross section) and
/// `voidage` the void fraction of the bed (finite, greater than 0 and less than 1); the other
/// inputs as in [`particle_reynolds_number`]. Computed as
/// `(rho_fluid * |velocity|) * (diameter / mu) / (1 - voidage)`. This is the Reynolds number
/// of the packed-bed correlations of this crate (`packed_bed` module).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"velocity"`, `"diameter"`, `"rho_fluid"`, `"mu"` or `"voidage"`
/// for an input outside its domain; [`Error::NoValue`] when the result is above the largest
/// value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::numbers::packed_bed_reynolds_number;
/// let re = packed_bed_reynolds_number(0.01_f64, 2e-3, 1000.0, 1e-3, 0.5).unwrap();
/// assert!((re - 40.0).abs() < 1e-12);
/// ```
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
/// `diameter`, `rho_particle`, `rho_fluid`, `mu` and the gravitational acceleration `g` are
/// each finite and greater than 0. Equal densities give 0. Computed as in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"rho_particle"`, `"rho_fluid"`, `"mu"` or `"g"` for
/// an input outside its domain; [`Error::NoValue`] when the result is above the largest value
/// of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::numbers::archimedes_number;
/// // A 0.1 mm sand grain (2650 kg/m^3) in water, g = 9.80665 m/s^2.
/// let ar = archimedes_number(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
/// assert!((ar - 16.180_972_5).abs() < 1e-9);
/// ```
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
