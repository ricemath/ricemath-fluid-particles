//! The transient settling of a sphere under Stokes drag.
//!
//! The model is `dv/dt = (v_terminal - v) / tau`, with `v(0) = v0`.
//! It has no added mass and no history (Basset) force. Velocities and distances
//! are signed, and all inputs must use consistent units.

use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;

/// The Stokes relaxation time of a sphere: `tau = rho_particle * diameter^2 / (18 * mu)`.
///
/// `diameter`, `rho_particle` and the dynamic viscosity `mu` must be finite and positive.
/// The model has no added mass and no history (Basset) force.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument order,
/// or [`Error::NoValue`] if the computation does not give a finite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::transient::stokes_relaxation_time;
///
/// assert_eq!(stokes_relaxation_time(2.0_f64, 9.0, 2.0), Ok(1.0));
/// ```
pub fn stokes_relaxation_time<T: Float>(diameter: T, rho_particle: T, mu: T) -> Result<T, Error> {
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("mu", mu)?;
    value(rho_particle * diameter * (diameter / mu) / T::from_f64(18.0))
}

/// The signed velocity `v0 * exp(-time / tau) + v_terminal * (1 - exp(-time / tau))`.
///
/// `time` must be finite and nonnegative, `tau` finite and positive, and the initial
/// velocity `v0` and terminal velocity `v_terminal` finite. The model has no added
/// mass and no history (Basset) force. Uses `exp_m1` to retain small changes in velocity.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument order,
/// or [`Error::NoValue`] if the computation does not give a finite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::transient::stokes_transient_velocity;
///
/// assert_eq!(stokes_transient_velocity(0.0_f64, 1.0, -0.5, 0.2), Ok(-0.5));
/// ```
pub fn stokes_transient_velocity<T: Float>(
    time: T,
    tau: T,
    v0: T,
    v_terminal: T,
) -> Result<T, Error> {
    check_non_negative("time", time)?;
    check_positive("tau", tau)?;
    check_finite("v0", v0)?;
    check_finite("v_terminal", v_terminal)?;
    let x = time / tau;
    let p = -(-x).exp_m1();
    value(v0 * (-x).exp() + v_terminal * p)
}

/// The signed distance `v_terminal * time + (v0 - v_terminal) * tau * (1 - exp(-time / tau))`.
///
/// `time` must be finite and nonnegative, `tau` finite and positive, and the initial
/// velocity `v0` and terminal velocity `v_terminal` finite. The model has no added
/// mass and no history (Basset) force.
///
/// With `x = time / tau` and `p = -exp_m1(-x)`, uses `tau * (v0 * p + v_terminal * q)`
/// for `x < 0.5`. The series `q = x^2/2 - x^3/6 + ...` avoids cancellation in `x - p`;
/// it stops when `abs(term) <= EPSILON * abs(sum)`, with at most 40 terms.
/// For `x >= 0.5`, uses `tau * v0 * p + v_terminal * (time - tau * p)`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, in argument order,
/// or [`Error::NoValue`] if the computation does not give a finite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::transient::stokes_transient_distance;
///
/// assert_eq!(stokes_transient_distance(0.0_f64, 1.0, 0.5, 0.2), Ok(0.0));
/// ```
pub fn stokes_transient_distance<T: Float>(
    time: T,
    tau: T,
    v0: T,
    v_terminal: T,
) -> Result<T, Error> {
    check_non_negative("time", time)?;
    check_positive("tau", tau)?;
    check_finite("v0", v0)?;
    check_finite("v_terminal", v_terminal)?;
    let x = time / tau;
    let p = -(-x).exp_m1();
    if x < T::HALF {
        let mut term = x * x / T::TWO;
        let mut q = term;
        for k in 3..=41 {
            term = -term * x / T::from_f64(f64::from(k));
            q = q + term;
            if term.abs() <= T::EPSILON * q.abs() {
                break;
            }
        }
        value(tau * (v0 * p + v_terminal * q))
    } else {
        value(tau * v0 * p + v_terminal * (time - tau * p))
    }
}
