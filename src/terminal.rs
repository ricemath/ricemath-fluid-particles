//! The terminal (settling) velocity of a particle in a fluid.
//!
//! Row: `TERMINAL-VELOCITY`. Spec: `spec/terminal.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions
//! `terminal_reynolds_number`, `terminal_velocity` and `stokes_terminal_velocity`.
//!
//! The force balance of a particle at its terminal velocity is `Cd(Re) Re^2 = 4 Ar / 3`
//! ([`crate::numbers::archimedes_number`]). [`terminal_reynolds_number`] solves that balance
//! for the Reynolds number with any drag law. The velocities are magnitudes: the particle
//! moves down when it is heavier than the fluid and up when it is lighter.
//!
//! ```text
//! Cd(Re) Re^2 = 4 Ar / 3 , solved for Re by bracketing and bisection
//! v = Re mu / (rho_fluid diameter)
//! Stokes: v = g diameter^2 |rho_particle - rho_fluid| / (18 mu) , for Re <= 1
//! ```

use crate::drag_basic::STOKES_RE_MAX;
use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::numbers::archimedes_number;

/// The upper bound on the halvings that search for the lower end of the bracket.
const MAX_HALVINGS: u16 = 2200;
/// The upper bound on the bisection steps.
const MAX_BISECTION_STEPS: u16 = 200;

/// The terminal Reynolds number: the root of `Cd(Re) Re^2 = 4 Ar / 3`.
///
/// `ar` is the Archimedes number (finite, at least 0) and `re_max` is the upper end of the
/// range of `drag` (finite, greater than 0). `drag` gives the drag coefficient at a Reynolds
/// number. An Archimedes number of 0 gives a Reynolds number of 0.
///
/// The root is found as follows. `t = 4 Ar / 3` and `h(Re) = Cd(Re) Re^2`. The search starts
/// at `hi = min(t / 24, re_max)` (the Stokes root; every drag law of this crate has
/// `Cd >= 24 / Re`). If `h(hi)` is still below `t`, `hi` becomes `re_max`. `lo` is then halved
/// from `hi / 2` until `h(lo) < t` (at most 2200 times). Bisection then runs for at most 200
/// steps, `mid = lo + (hi - lo) / 2`, and stops when `mid` is not strictly inside the bracket.
/// `h(mid) < t` moves `lo`, otherwise `hi`. The result is the end whose `|h - t|` is smaller,
/// or `hi` on a tie.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"ar"` or `"re_max"` when an input is outside its domain;
/// [`Error::OutOfRange`] `"ar"` when the root is above `re_max`; [`Error::NoValue`] when
/// `4 Ar / 3` is not finite or the lower end of the bracket underflows to 0. An error returned
/// by `drag` is returned unchanged.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient;
/// // Stokes' law: Re = Ar / 18. Ar = 9 gives Re = 0.5.
/// let re = ricemath_fluid_particles::terminal::terminal_reynolds_number(
///     9.0_f64,
///     1.0,
///     stokes_drag_coefficient::<f64>,
/// )
/// .unwrap();
/// assert_eq!(re, 0.5);
/// ```
pub fn terminal_reynolds_number<T: Float, F: Fn(T) -> Result<T, Error>>(
    ar: T,
    re_max: T,
    drag: F,
) -> Result<T, Error> {
    check_non_negative("ar", ar)?;
    check_positive("re_max", re_max)?;
    if ar <= T::ZERO {
        return Ok(T::ZERO);
    }
    let t = value((ar * T::from_f64(4.0)) / T::from_f64(3.0))?;
    let h = |re: T| -> Result<T, Error> {
        let cd = drag(re)?;
        Ok(cd * re * re)
    };
    let mut hi = (t / T::from_f64(24.0)).min(re_max);
    if h(hi)? < t {
        hi = re_max;
        if h(hi)? < t {
            return Err(Error::OutOfRange {
                name: "ar",
                reason: "the terminal Reynolds number is above the range of the drag law",
            });
        }
    }
    let mut lo = hi / T::TWO;
    let mut halvings: u16 = 0;
    if lo <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the lower end of the bracket underflowed to 0",
        });
    }
    while h(lo)? >= t {
        hi = lo;
        lo = lo / T::TWO;
        halvings += 1;
        if lo <= T::ZERO {
            return Err(Error::NoValue {
                reason: "the lower end of the bracket underflowed to 0",
            });
        }
        if halvings >= MAX_HALVINGS {
            return Err(Error::NoValue {
                reason: "the lower end of the bracket was not found",
            });
        }
    }
    for _ in 0..MAX_BISECTION_STEPS {
        let mid = lo + (hi - lo) / T::TWO;
        if mid <= lo || mid >= hi {
            break;
        }
        if h(mid)? < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let at_lo = (h(lo)? - t).abs();
    let at_hi = (h(hi)? - t).abs();
    value(if at_lo < at_hi { lo } else { hi })
}

/// The terminal velocity with any drag law, `Re mu / (rho_fluid diameter)`.
///
/// `diameter`, `rho_particle`, `rho_fluid`, `mu` and `g` are the inputs of
/// [`crate::numbers::archimedes_number`] (each finite and greater than 0), checked in that
/// order. `re_max` and `drag` are as in [`terminal_reynolds_number`]. The Reynolds number is
/// the root of the force balance, and the velocity is `(Re / diameter) * (mu / rho_fluid)`.
/// The result is a magnitude.
///
/// # Errors
///
/// The errors of [`crate::numbers::archimedes_number`] and of [`terminal_reynolds_number`],
/// and [`Error::NoValue`] when the velocity is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient;
/// // These inputs give Ar = 18, so Stokes' law gives Re = 1 and v = 1.
/// let v = ricemath_fluid_particles::terminal::terminal_velocity(
///     0.5_f64,
///     3.0,
///     1.0,
///     0.5,
///     18.0,
///     1.0,
///     stokes_drag_coefficient::<f64>,
/// )
/// .unwrap();
/// assert_eq!(v, 1.0);
/// ```
pub fn terminal_velocity<T: Float, F: Fn(T) -> Result<T, Error>>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    g: T,
    re_max: T,
    drag: F,
) -> Result<T, Error> {
    let ar = archimedes_number(diameter, rho_particle, rho_fluid, mu, g)?;
    let re = terminal_reynolds_number(ar, re_max, drag)?;
    value((re / diameter) * (mu / rho_fluid))
}

/// Stokes' terminal velocity `g diameter^2 |rho_particle - rho_fluid| / (18 mu)`.
///
/// `diameter`, `rho_particle`, `rho_fluid`, `mu` and `g` are each finite and greater than 0,
/// checked in that order. Computed as
/// `g * diameter * (diameter / mu) * |rho_particle - rho_fluid| / 18`. The result is a
/// magnitude. Stokes' law holds for a particle Reynolds number up to
/// [`crate::drag_basic::STOKES_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"rho_particle"`, `"rho_fluid"`, `"mu"` or `"g"`
/// when an input is outside its domain; [`Error::OutOfRange`] `"diameter"` when the particle
/// Reynolds number `rho_fluid v diameter / mu` is above [`crate::drag_basic::STOKES_RE_MAX`];
/// [`Error::NoValue`] when the velocity is not finite.
///
/// # Example
///
/// ```
/// // g = 18, diameter = 0.5, mu = 0.5 and |drho| = 2 give v = 1, and Re = 1.
/// let v = ricemath_fluid_particles::terminal::stokes_terminal_velocity(
///     0.5_f64, 3.0, 1.0, 0.5, 18.0,
/// )
/// .unwrap();
/// assert_eq!(v, 1.0);
/// ```
pub fn stokes_terminal_velocity<T: Float>(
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
    let v = g * diameter * (diameter / mu) * (rho_particle - rho_fluid).abs() / T::from_f64(18.0);
    let re = rho_fluid * v * diameter / mu;
    if re > T::from_f64(STOKES_RE_MAX) {
        return Err(Error::OutOfRange {
            name: "diameter",
            reason: "the particle Reynolds number is above the range of Stokes' law",
        });
    }
    value(v)
}
