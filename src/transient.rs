//! The transient settling of a sphere under Stokes drag.
//!
//! The model is `dv/dt = (v_terminal - v) / tau`, with `v(0) = v0`.
//! It has no added mass and no history (Basset) force. Velocities and distances
//! are signed, and all inputs must use consistent units.

use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;

mod uncertain_part;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

/// Tells you how long a particle needs to adjust to a new fluid speed. A short time means that it follows the fluid fast.
///
/// The Stokes relaxation time of a sphere: `tau = rho_particle * diameter^2 / (18 * mu)`.
///
/// # Usage
///
/// Use this time scale for a sphere under Stokes drag, without added mass or history force.
/// Use [`crate::stokes_terminal_velocity`] for the steady settling speed instead.
/// Inputs must be finite and positive: `diameter` (m), `rho_particle` (kg/m³),
/// and dynamic viscosity `mu` (Pa s) give a relaxation time in seconds.
/// Other consistent unit systems work too; do not mix diameter in mm with SI inputs,
/// or substitute kinematic viscosity for `mu`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `diameter`, `rho_particle`, or `mu` is
/// nonfinite, zero, or negative; the first invalid argument is named in argument order.
/// Returns [`Error::NoValue`] if valid inputs produce a nonfinite computation,
/// for example through overflow with a large diameter or a small viscosity.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::stokes_relaxation_time;
///
/// # fn main() -> Result<(), ricemath_fluid_particles::Error> {
/// // A small grain in a viscous fluid; all inputs are SI.
/// let tau = stokes_relaxation_time(1e-4_f64, 2650.0, 1e-3)?;
/// let expected = 2650.0 * 1e-8 / (18.0 * 1e-3);
/// assert!((tau - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// # Ok(())
/// # }
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Give `tau` to [`crate::stokes_transient_velocity`] or [`crate::stokes_transient_distance`]. For the final speed, use [`crate::stokes_terminal_velocity`].
/// The method is described in the article [Exponential decay](https://en.wikipedia.org/wiki/Exponential_decay).
///
/// # See also
///
/// - [`stokes_transient_velocity`]: velocity at a time using this relaxation time.
/// - [`stokes_transient_distance`]: signed distance traveled using this relaxation time.
/// - [`crate::stokes_terminal_velocity`]: steady settling speed from particle and fluid properties.
///
/// # References
///
/// Method: `docs/methods/transient.md`, section `stokes_relaxation_time`.
pub fn stokes_relaxation_time<T: Float>(diameter: T, rho_particle: T, mu: T) -> Result<T, Error> {
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("mu", mu)?;
    value(rho_particle * diameter * (diameter / mu) / T::from_f64(18.0))
}

/// Tells you how fast a particle moves some time after it starts to fall or to slow down.
///
/// The signed velocity `v0 * exp(-time / tau) + v_terminal * (1 - exp(-time / tau))`.
///
/// # Usage
///
/// Use for a sphere's velocity during Stokes relaxation; use
/// [`stokes_transient_distance`] for its signed displacement instead.
/// `time` must be finite and >= 0, and `tau` finite and > 0, both in seconds in SI.
/// `v0` and `v_terminal` must be finite signed velocities in m/s in SI.
/// Use consistent units and the same positive direction for both velocities.
/// At zero time the result is `v0`; zero `tau` is invalid, even at zero time.
/// The model omits added mass and history force; `exp_m1` retains small velocity changes.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `time`, or
/// nonpositive `tau`; the first invalid argument is named in argument order.
/// Returns [`Error::NoValue`] if valid inputs produce a nonfinite computation,
/// for example if the velocity terms overflow when added.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::stokes_transient_velocity;
///
/// # fn main() -> Result<(), ricemath_fluid_particles::Error> {
/// // Initial upward motion, with downward chosen positive; SI units.
/// let velocity = stokes_transient_velocity(0.0_f64, 0.01, -0.5, 0.02)?;
/// assert_eq!(velocity, -0.5);
/// # Ok(())
/// # }
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Get `tau` from [`crate::stokes_relaxation_time`] and `v_terminal` from [`crate::stokes_terminal_velocity`]. For the distance covered, use [`crate::stokes_transient_distance`].
/// The method is described in the article [Exponential decay](https://en.wikipedia.org/wiki/Exponential_decay).
///
/// # See also
///
/// - [`stokes_relaxation_time`]: computes `tau` from particle properties and viscosity.
/// - [`stokes_transient_distance`]: integrates the velocity over the elapsed time.
/// - [`crate::stokes_terminal_velocity`]: computes the steady speed, not the transient velocity.
///
/// # References
///
/// Method: `docs/methods/transient.md`, section `stokes_transient_velocity`.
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

/// Tells you how far a particle has moved some time after it starts to fall or to slow down.
///
/// The signed distance `v_terminal * time + (v0 - v_terminal) * tau * (1 - exp(-time / tau))`.
///
/// # Usage
///
/// Use for a sphere's signed displacement from its initial position under Stokes drag;
/// use [`stokes_transient_velocity`] for velocity at that time instead.
/// `time` must be finite and >= 0, and `tau` finite and > 0, both in seconds in SI.
/// `v0` and `v_terminal` must be finite signed velocities in m/s; output is in metres.
/// Use consistent units and the same positive direction for both velocities.
/// Zero time gives zero displacement; displacement can be negative and is not path length.
/// The model omits added mass and history force and avoids cancellation near zero time.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, negative `time`, or
/// nonpositive `tau`; the first invalid argument is named in argument order.
/// Returns [`Error::NoValue`] if valid inputs produce a nonfinite computation,
/// for example through overflow in a velocity-time product.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::stokes_transient_distance;
///
/// # fn main() -> Result<(), ricemath_fluid_particles::Error> {
/// // Displacement is measured from the initial position; SI units.
/// let distance = stokes_transient_distance(0.0_f64, 0.01, -0.5, 0.02)?;
/// assert_eq!(distance, 0.0);
/// # Ok(())
/// # }
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// Get `tau` from [`crate::stokes_relaxation_time`] and `v_terminal` from [`crate::stokes_terminal_velocity`]. For the speed at the same time, use [`crate::stokes_transient_velocity`].
/// The method is described in the article [Exponential decay](https://en.wikipedia.org/wiki/Exponential_decay).
///
/// # See also
///
/// - [`stokes_relaxation_time`]: computes `tau` from particle properties and viscosity.
/// - [`stokes_transient_velocity`]: velocity rather than its time integral.
/// - [`crate::stokes_terminal_velocity`]: the steady speed used as `v_terminal` with a chosen sign.
///
/// # References
///
/// Method: `docs/methods/transient.md`, section `stokes_transient_distance`.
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

// Uncertain forms; the formulas are in the private submodule `uncertain_part`.

/// The Stokes relaxation time with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`stokes_relaxation_time`], each as one measured number. The value has the bits of the
/// plain result; the standard deviation is first order, in the unit of the result. A
/// `near_limit` warning names an input whose two-standard-deviation interval leaves its range.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; a standard deviation that is negative or
/// nonfinite names its input. An output without a single finite slope is unavailable.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::{transient::stokes_relaxation_time_u, uncertain::Measured};
/// let [diameter, rho_particle, mu] = [1e-4_f64, 2650.0, 1e-3].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = stokes_relaxation_time_u(diameter, rho_particle, mu).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stokes_relaxation_time_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `stokes_relaxation_time`; its sources are listed there.
pub fn stokes_relaxation_time_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::stokes_relaxation_time_u(diameter, rho_particle, mu)
}

/// The Stokes relaxation time with the full gradient and optional correlations.
///
/// # Usage
///
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults to
/// the identity and must be symmetric, with unit diagonal and positive semidefinite. The
/// gradient holds the partial derivative of every input, also of an exact one.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; rejects invalid standard deviations and
/// correlations.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::transient::stokes_relaxation_time_propagate;
/// let v = [1e-4_f64, 2650.0, 1e-3];
/// let p = stokes_relaxation_time_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stokes_relaxation_time_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `stokes_relaxation_time`; its sources are listed there.
pub fn stokes_relaxation_time_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    uncertain_part::stokes_relaxation_time_propagate(values, std_dev, correlation)
}

/// The Stokes transient velocity with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`stokes_transient_velocity`], each as one measured number. The value has the bits of the
/// plain result; the standard deviation is first order, in the unit of the result. A
/// `near_limit` warning names an input whose two-standard-deviation interval leaves its range.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; a standard deviation that is negative or
/// nonfinite names its input. An output without a single finite slope is unavailable.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::{transient::stokes_transient_velocity_u, uncertain::Measured};
/// let [time, tau, v0, v_terminal] = [0.05_f64, 0.01, -0.5, 0.02].map(|x| Measured::new(x, 0.001 * x.abs()).unwrap());
/// let r = stokes_transient_velocity_u(time, tau, v0, v_terminal).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stokes_transient_velocity_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `stokes_transient_velocity`; its sources are listed there.
pub fn stokes_transient_velocity_u<T: Float>(
    time: Measured<T>,
    tau: Measured<T>,
    v0: Measured<T>,
    v_terminal: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::stokes_transient_velocity_u(time, tau, v0, v_terminal)
}

/// The Stokes transient velocity with the full gradient and optional correlations.
///
/// # Usage
///
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults to
/// the identity and must be symmetric, with unit diagonal and positive semidefinite. The
/// gradient holds the partial derivative of every input, also of an exact one.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; rejects invalid standard deviations and
/// correlations.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::transient::stokes_transient_velocity_propagate;
/// let v = [0.05_f64, 0.01, -0.5, 0.02];
/// let p = stokes_transient_velocity_propagate(v, v.map(|x| 0.001 * x.abs()), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stokes_transient_velocity_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `stokes_transient_velocity`; its sources are listed there.
pub fn stokes_transient_velocity_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    uncertain_part::stokes_transient_velocity_propagate(values, std_dev, correlation)
}

/// The Stokes transient distance with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`stokes_transient_distance`], each as one measured number. The value has the bits of the
/// plain result; the standard deviation is first order, in the unit of the result. A
/// `near_limit` warning names an input whose two-standard-deviation interval leaves its range.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; a standard deviation that is negative or
/// nonfinite names its input. An output without a single finite slope is unavailable.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::{transient::stokes_transient_distance_u, uncertain::Measured};
/// let [time, tau, v0, v_terminal] = [0.05_f64, 0.01, -0.5, 0.02].map(|x| Measured::new(x, 0.001 * x.abs()).unwrap());
/// let r = stokes_transient_distance_u(time, tau, v0, v_terminal).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stokes_transient_distance_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `stokes_transient_distance`; its sources are listed there.
pub fn stokes_transient_distance_u<T: Float>(
    time: Measured<T>,
    tau: Measured<T>,
    v0: Measured<T>,
    v_terminal: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::stokes_transient_distance_u(time, tau, v0, v_terminal)
}

/// The Stokes transient distance with the full gradient and optional correlations.
///
/// # Usage
///
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults to
/// the identity and must be symmetric, with unit diagonal and positive semidefinite. The
/// gradient holds the partial derivative of every input, also of an exact one.
///
/// # Errors
///
/// Wraps the errors of the plain call in `Plain`; rejects invalid standard deviations and
/// correlations.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::transient::stokes_transient_distance_propagate;
/// let v = [0.05_f64, 0.01, -0.5, 0.02];
/// let p = stokes_transient_distance_propagate(v, v.map(|x| 0.001 * x.abs()), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stokes_transient_distance_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `stokes_transient_distance`; its sources are listed there.
pub fn stokes_transient_distance_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    uncertain_part::stokes_transient_distance_propagate(values, std_dev, correlation)
}

#[rustfmt::skip]
#[path = "generated/transient.rs"]
mod forms;
pub use forms::*;
