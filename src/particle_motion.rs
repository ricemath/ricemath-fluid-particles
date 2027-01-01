//! Unsteady motion of a sphere: the Basset history force and a trajectory step.
//!
//! The history force is that of A. B. Basset (1888); the trajectory uses the equation of
//! motion with drag, buoyancy and added mass (coefficient 1/2) and the classical fourth-order
//! Runge-Kutta method. Commonly quoted forms; no source text was read (`read: none`,
//! locator `missing`).

use crate::error::{Error, check_finite, check_positive, value};
use crate::float::Float;

/// The Basset history force on a sphere at the time of the last sample.
///
/// `F = -(3/2) d^2 sqrt(pi rho_fluid mu) [ w(0)/sqrt(t) + integral_0^t w'(s)/sqrt(t - s) ds ]`,
/// where `w` is the particle velocity minus the fluid velocity. `w` is taken as linear
/// between samples, and each piece is integrated exactly. The `w(0)` term is the jump from
/// rest at time 0.
///
/// # Usage
///
/// `relative_velocity` holds at least 2 samples (m/s) at equal time steps `dt` (s) from time
/// 0. SI: m, kg/m^3, Pa s; result N, positive in the direction of positive velocity. Creeping
/// flow is assumed. The cost is linear in the number of samples.
///
/// # Errors
///
/// [`Error::InvalidInput`] for fewer than 2 samples, a nonfinite sample or a non-positive
/// scalar; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::particle_motion::basset_history_force;
/// // No relative motion gives no force.
/// assert_eq!(basset_history_force(&[0.0_f64, 0.0], 0.1, 1e-3, 1000.0, 1e-3), Ok(-0.0));
/// ```
///
/// Precision: all arithmetic is in `T`; roots use `libm`.
///
/// # See also
///
/// - [`particle_trajectory_step`], which does not include this force.
///
/// # References
///
/// Method: `docs/methods/particle_motion.md`, section `basset_history_force`.
/// - Gap: source not yet in the register; no source text was read.
pub fn basset_history_force<T: Float>(
    relative_velocity: &[T],
    dt: T,
    diameter: T,
    rho_fluid: T,
    mu: T,
) -> Result<T, Error> {
    let (Some(&first), Some(&last)) = (relative_velocity.first(), relative_velocity.last()) else {
        return Err(Error::InvalidInput {
            name: "relative_velocity",
            reason: "needs at least 2 samples",
        });
    };
    if relative_velocity.len() < 2 {
        return Err(Error::InvalidInput {
            name: "relative_velocity",
            reason: "needs at least 2 samples",
        });
    }
    check_finite("relative_velocity", first)?;
    check_finite("relative_velocity", last)?;
    check_positive("dt", dt)?;
    check_positive("diameter", diameter)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    // Sum from the newest interval back: `age` counts steps before the final time.
    let mut sum = T::ZERO;
    let mut age = T::ZERO;
    let mut root = T::ZERO;
    let mut newer = last;
    for &older in relative_velocity.iter().rev().skip(1) {
        check_finite("relative_velocity", older)?;
        age = age + T::ONE;
        let next = age.sqrt();
        // sqrt(age) - sqrt(age - 1), written without cancellation.
        sum = sum + (newer - older) / (next + root);
        root = next;
        newer = older;
    }
    let integral = T::TWO * sum / dt.sqrt() + first / (dt.sqrt() * root);
    let factor = T::from_f64(1.5)
        * diameter
        * diameter
        * (T::from_f64(core::f64::consts::PI) * rho_fluid * mu).sqrt();
    value(-(factor * integral))
}

/// Basset force with independent measured history samples and physical inputs.
///
/// # Usage
/// `work` must have the same length as `relative_velocity`; it receives nominal
/// samples for the plain call. SI units and input limits match [`basset_history_force`].
/// The method allocates nothing and takes linear time in the history length.
///
/// # Errors
/// A wrong work length or a plain input error is returned as `UncertainError::Plain`.
/// Nonfinite uncertainty returns `UncertainError::Unavailable`.
///
/// # Examples
/// ```
/// use ricemath_fluid_particles::{particle_motion::basset_history_force_u, uncertain::Measured};
/// let e = Measured::<f64>::exact;
/// let history = [e(0.0), Measured::new(1.0, 0.01)?];
/// let force = basset_history_force_u(&history, &mut [0.0; 2], e(0.1), e(0.001), e(1000.0), e(0.001))?;
/// assert!(force.std_dev > 0.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
/// Precision: the value is the plain `T` result bit for bit; analytic derivatives
/// and the independent-input root sum of squares use f64, then round to `T`.
///
/// # See also
/// [`basset_history_force`] defines the piecewise-linear history integral.
///
/// # References
///
/// Method: `docs/methods/particle_motion.md`, section `basset_history_force_u`.
pub fn basset_history_force_u<T: Float>(
    relative_velocity: &[crate::uncertain::Measured<T>],
    work: &mut [T],
    dt: crate::uncertain::Measured<T>,
    diameter: crate::uncertain::Measured<T>,
    rho_fluid: crate::uncertain::Measured<T>,
    mu: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    use crate::uncertain::{Uncertain, near, unavailable};
    if work.len() != relative_velocity.len() {
        return Err(Error::InvalidInput {
            name: "work",
            reason: "must match relative_velocity length",
        }
        .into());
    }
    for (out, sample) in work.iter_mut().zip(relative_velocity) {
        *out = sample.value();
    }
    let value = basset_history_force(
        work,
        dt.value(),
        diameter.value(),
        rho_fluid.value(),
        mu.value(),
    )?;
    let [t, d, rho, viscosity] = [dt, diameter, rho_fluid, mu].map(|m| m.value().to_f64());
    let factor =
        (3.0 / 2.0) * d * d * libm::sqrt(core::f64::consts::PI * rho * viscosity) / libm::sqrt(t);
    let mut age = 0.0_f64;
    let mut root = 0.0_f64;
    let mut previous = 0.0;
    let mut sd = 0.0;
    let mut samples = relative_velocity.iter().rev().peekable();
    while let Some(sample) = samples.next() {
        let coefficient = if samples.peek().is_none() {
            1.0 / root - 2.0 * previous
        } else {
            age += 1.0;
            let next = libm::sqrt(age);
            let weight = 1.0 / (next + root);
            let coefficient = 2.0 * (weight - previous);
            previous = weight;
            root = next;
            coefficient
        };
        if sample.std_dev() > T::ZERO {
            sd = libm::hypot(sd, factor * coefficient * sample.std_dev().to_f64());
        }
    }
    let v = value.to_f64();
    let derivatives = [
        -(1.0 / 2.0) * v / t,
        2.0 * v / d,
        (1.0 / 2.0) * v / rho,
        (1.0 / 2.0) * v / viscosity,
    ];
    let mut warning = None;
    for ((m, derivative), name) in [dt, diameter, rho_fluid, mu]
        .into_iter()
        .zip(derivatives)
        .zip(["dt", "diameter", "rho_fluid", "mu"])
    {
        if m.std_dev() > T::ZERO {
            sd = libm::hypot(sd, derivative * m.std_dev().to_f64());
        }
        warning = warning.or_else(|| {
            near(
                m.value().to_f64(),
                m.std_dev().to_f64(),
                0.0,
                f64::INFINITY,
                name,
            )
        });
    }
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(unavailable("propagated std_dev overflows"));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// The sphere, the fluid and gravity for [`particle_trajectory_step`]. SI units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SphereInFluid<T: Float> {
    /// Sphere diameter, m.
    pub diameter: T,
    /// Sphere density, kg/m^3.
    pub rho_particle: T,
    /// Fluid density, kg/m^3.
    pub rho_fluid: T,
    /// Dynamic viscosity of the fluid, Pa s.
    pub mu: T,
    /// Gravity in the positive `y` direction, m/s^2 (any sign).
    pub g: T,
    /// Uniform, steady velocity of the fluid `[x, y]`, m/s.
    pub fluid_velocity: [T; 2],
}

/// `a + h * b`, part by part.
fn add_scaled<T: Float>(a: [T; 4], b: [T; 4], h: T) -> [T; 4] {
    let [a0, a1, a2, a3] = a;
    let [b0, b1, b2, b3] = b;
    [a0 + h * b0, a1 + h * b1, a2 + h * b2, a3 + h * b3]
}

/// One Runge-Kutta step of the motion of a sphere in a uniform, steady fluid stream.
///
/// The state is `[x, y, vx, vy]`; gravity `g` acts in the positive `y` direction. With
/// `w = v - fluid_velocity`, the model is:
///
/// ```text
/// (rho_particle + rho_fluid/2) dv/dt = (rho_particle - rho_fluid) g
///                                      - (3/4) (rho_fluid / d) Cd(Re) |w| w
/// ```
///
/// # Usage
///
/// SI: m, m/s, kg/m^3, Pa s, m/s^2, s. `drag_law` gives `Cd` for `Re > 0`, for example
/// [`crate::schiller_naumann_drag_coefficient`]; it is not called at `Re = 0`. Choose `dt`
/// well below the relaxation time. Call again with the result to follow the path.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; an error of `drag_law` is
/// returned unchanged; [`Error::NoValue`] on overflow or an unstable step.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::particle_motion::{SphereInFluid, particle_trajectory_step};
/// use ricemath_fluid_particles::stokes_drag_coefficient;
/// let sand = SphereInFluid {
///     diameter: 1e-4_f64,
///     rho_particle: 2650.0,
///     rho_fluid: 1000.0,
///     mu: 1e-3,
///     g: 9.81,
///     fluid_velocity: [0.0, 0.0],
/// };
/// let next = particle_trajectory_step([0.0; 4], sand, 1e-4, stokes_drag_coefficient).unwrap();
/// assert!(next[3] > 0.0);
/// ```
///
/// Precision: all arithmetic is in `T`; roots use `libm`.
///
/// # See also
///
/// - [`crate::stokes_transient_velocity`]: closed form for Stokes drag without added mass.
/// - [`basset_history_force`]: not included in this step.
///
/// # References
///
/// Method: `docs/methods/particle_motion.md`, section `particle_trajectory_step`.
pub fn particle_trajectory_step<T: Float>(
    state: [T; 4],
    sphere: SphereInFluid<T>,
    dt: T,
    drag_law: impl Fn(T) -> Result<T, Error>,
) -> Result<[T; 4], Error> {
    let SphereInFluid {
        diameter,
        rho_particle,
        rho_fluid,
        mu,
        g,
        fluid_velocity,
    } = sphere;
    for part in state {
        check_finite("state", part)?;
    }
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    check_finite("g", g)?;
    check_finite("fluid_velocity", fluid_velocity[0])?;
    check_finite("fluid_velocity", fluid_velocity[1])?;
    check_positive("dt", dt)?;
    let mass = rho_particle + T::HALF * rho_fluid;
    let weight = (rho_particle - rho_fluid) / mass * g;
    let rate = |s: [T; 4]| -> Result<[T; 4], Error> {
        let wx = s[2] - fluid_velocity[0];
        let wy = s[3] - fluid_velocity[1];
        let speed = (wx * wx + wy * wy).sqrt();
        let mut k = T::ZERO;
        if speed > T::ZERO {
            let cd = drag_law(value(rho_fluid * speed * (diameter / mu))?)?;
            k = T::from_f64(0.75) * cd * speed / diameter * (rho_fluid / mass);
        }
        Ok([s[2], s[3], -(k * wx), weight - k * wy])
    };
    let advance = |k: [T; 4], h: T| add_scaled(state, k, h);
    let k1 = rate(state)?;
    let k2 = rate(advance(k1, T::HALF * dt))?;
    let k3 = rate(advance(k2, T::HALF * dt))?;
    let k4 = rate(advance(k3, dt))?;
    let sixth = dt / T::from_f64(6.0);
    let inner = add_scaled(add_scaled(k1, k2, T::TWO), k3, T::TWO);
    let next = add_scaled(state, add_scaled(inner, k4, T::ONE), sixth);
    for part in next {
        value(part)?;
    }
    Ok(next)
}

#[rustfmt::skip]
#[path = "generated/particle_motion.rs"]
mod forms;
pub use forms::*;
