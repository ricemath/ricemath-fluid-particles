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

/// Finds the Reynolds number of a particle that falls at its steady speed. Use it when you pick the drag law yourself.
///
/// The terminal Reynolds number: the root of `Cd(Re) Re^2 = 4 Ar / 3`.
///
/// # Usage
///
/// Use to solve a custom drag law from dimensionless `ar` (finite and >= 0);
/// use [`terminal_velocity`] when physical properties and a speed are wanted.
/// `re_max` is the finite, positive, dimensionless upper limit of `drag`.
/// The closure maps positive particle Re to dimensionless Cd; use a law with
/// `Cd >= 24 / Re` and increasing `Cd Re^2`, as in this crate's correlations.
/// Zero Ar gives zero Re without evaluating `drag`; a root beyond `re_max` is rejected.
/// Do not supply packed-bed Re or extrapolate a law by increasing its limit.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `ar`, or nonfinite/nonpositive `re_max`;
/// [`Error::OutOfRange`] on `"ar"` when the root exceeds `re_max`;
/// [`Error::NoValue`] if `4 Ar / 3` is nonfinite, the lower bracket underflows to zero,
/// or no lower bracket is found within 2200 halvings. Errors from `drag` propagate unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::terminal_reynolds_number;
/// use ricemath_fluid_particles::stokes_drag_coefficient;
/// // Stokes' law: Re = Ar / 18. Ar = 9 gives Re = 0.5.
/// let re = terminal_reynolds_number(
///     9.0_f64,
///     1.0,
///     stokes_drag_coefficient::<f64>,
/// )
/// .unwrap();
/// assert_eq!(re, 0.5);
/// ```
///
/// # How it fits
///
/// Compute `ar` with [`crate::archimedes_number`]. Give a drag function and its range limit, for example [`crate::schiller_naumann_drag_coefficient`] with 1000. Then [`crate::terminal_velocity`] turns the result into a speed.
/// The method is described in the article [Bisection method](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// [`terminal_velocity`] converts the solution to speed; [`crate::archimedes_number`] computes Ar;
/// [`crate::drag_coefficient`] supplies built-in laws.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
/// Delegated laws or caller closures retain their own precision policy.
///
/// # References
///
/// Method: `docs/methods/terminal.md`, section `terminal_reynolds_number`.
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

/// Tells you how fast a particle falls at a steady speed in a fluid, with the drag law that you give. Use it for sand in water, dust in air and similar jobs.
///
/// The terminal velocity with any drag law, `Re mu / (rho_fluid diameter)`.
///
/// # Usage
///
/// Use for terminal speed with a custom drag closure; use [`crate::settling_velocity`]
/// for a built-in law or [`stokes_terminal_velocity`] for creeping flow.
/// `diameter` (m), `rho_particle` and `rho_fluid` (kg/m^3), dynamic viscosity `mu` (Pa s),
/// and acceleration `g` (m/s^2) are finite and > 0, in one consistent unit set.
/// `re_max` is finite and > 0; it and `drag` follow [`terminal_reynolds_number`].
/// The result is a magnitude (SI: m/s), zero for equal densities, even for a rising particle.
/// Do not use kinematic viscosity or interpret the result as a signed velocity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or nonpositive physical inputs or `re_max`;
/// [`Error::OutOfRange`] on `"ar"` when terminal Re exceeds the law's limit;
/// [`Error::NoValue`] for nonfinite Ar, force-balance target or speed, or an
/// unrepresentable lower bracket or one not found within 2200 halvings.
/// Errors from `drag` propagate unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::terminal_velocity;
/// use ricemath_fluid_particles::stokes_drag_coefficient;
/// // SI units: a particle in a viscous liquid; the resulting Re is 0.25.
/// let speed = terminal_velocity(
///     1.0_f64 / 2048.0, 2048.0, 1024.0, 1.0 / 64.0, 9.0,
///     1.0, stokes_drag_coefficient::<f64>,
/// ).unwrap();
/// assert_eq!(speed, 1.0 / 128.0);
/// ```
///
/// # How it fits
///
/// For slow flow, [`crate::stokes_terminal_velocity`] is a one-step formula. To pick a built-in law with a setting, use [`crate::settling_velocity`]. For the speed before the steady state, see [`crate::stokes_transient_velocity`].
/// The method is described in the article [Terminal velocity](https://en.wikipedia.org/wiki/Terminal_velocity).
///
/// # See also
///
/// [`terminal_reynolds_number`] returns dimensionless Re; [`crate::settling_velocity`] selects
/// a built-in law; [`stokes_terminal_velocity`] uses a closed form for Re <= 1.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
/// Delegated laws or caller closures retain their own precision policy.
///
/// # References
///
/// Method: `docs/methods/terminal.md`, section `terminal_velocity`.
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

/// Tells you how fast a small particle falls in a thick fluid. It is the quick closed formula for slow flow.
///
/// Stokes' terminal velocity `g diameter^2 |rho_particle - rho_fluid| / (18 mu)`.
///
/// # Usage
///
/// Use for closed-form terminal speed in creeping flow; use [`crate::settling_velocity`]
/// with another law when the resulting particle Reynolds number exceeds 1.
/// `diameter` (m), `rho_particle` and `rho_fluid` (kg/m^3), dynamic viscosity `mu` (Pa s),
/// and acceleration `g` (m/s^2) are finite and > 0, in one consistent unit set.
/// The result is a magnitude (SI: m/s); equal densities give zero.
/// Do not use kinematic viscosity or interpret the result as a signed velocity.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"diameter"`, `"rho_particle"`, `"rho_fluid"`, `"mu"` or `"g"`
/// when an input is outside its domain; [`Error::OutOfRange`] `"diameter"` when the particle
/// Reynolds number `rho_fluid v diameter / mu` is above [`crate::drag_basic::STOKES_RE_MAX`];
/// [`Error::NoValue`] when the velocity is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::stokes_terminal_velocity;
/// // SI units: a particle in a viscous liquid; the resulting Re is 0.25.
/// let speed = stokes_terminal_velocity(
///     1.0_f64 / 2048.0, 2048.0, 1024.0, 1.0 / 64.0, 9.0,
/// ).unwrap();
/// assert_eq!(speed, 1.0 / 128.0);
/// // A 0.1 mm sand grain (2650 kg/m^3) in water falls at about 9 mm/s.
/// let sand = stokes_terminal_velocity(1e-4_f64, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
/// assert!((sand - 0.008_989_429).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// If `Re` can be above 1, use [`crate::terminal_velocity`] or [`crate::settling_velocity`]. [`crate::stokes_relaxation_time`] tells how fast the particle reaches this speed.
/// The method is described in the article [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law).
///
/// # See also
///
/// [`terminal_velocity`] accepts a custom law; [`crate::settling_velocity`] selects a built-in
/// law; [`crate::stokes_transient_velocity`] gives speed before terminal conditions.
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/terminal.md`, section `stokes_terminal_velocity`.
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

use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError, Warning};

type Core<const N: usize> = Result<(Dual<N>, Option<Warning>), UncertainError>;

/// The stokes terminal velocity with measured inputs, in the order of [`stokes_terminal_velocity`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{terminal::stokes_terminal_velocity_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = stokes_terminal_velocity_u(m(1e-4), m(2650.0), m(1000.0), m(1e-3), m(9.80665)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`stokes_terminal_velocity_propagate`]
///
/// # References
///
/// Same method as `stokes_terminal_velocity`; its sources are listed there.
pub fn stokes_terminal_velocity_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter, rho_particle, rho_fluid, mu, g];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(stokes_terminal_velocity_propagation(values, sd, None, false)?.output)
}

/// The stokes terminal velocity with the full gradient and optional correlations in plain-input order.
///
/// # Usage
/// `values` and `std_dev` follow the plain argument order. The correlation matrix defaults
/// to the identity and must be symmetric, with unit diagonal and positive semidefinite.
/// The gradient holds the partial derivative of every input, also of an exact one.
/// # Errors
/// Wraps nominal errors in `Plain`; rejects invalid standard deviations and correlations.
/// Nonfinite gradients or uncertainty are unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::terminal::stokes_terminal_velocity_propagate;
/// let v: [f64; 5] = [1e-4, 2650.0, 1000.0, 1e-3, 9.80665];
/// let p = stokes_terminal_velocity_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`stokes_terminal_velocity_u`]
///
/// # References
///
/// Same method as `stokes_terminal_velocity`; its sources are listed there.
pub fn stokes_terminal_velocity_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    stokes_terminal_velocity_propagation(values, std_dev, correlation, true)
}

fn stokes_terminal_velocity_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [diameter, rho_particle, rho_fluid, mu, g] = values;
    let value = stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)?;
    let names = ["diameter", "rho_particle", "rho_fluid", "mu", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) =
        stokes_terminal_velocity_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
            (0.0, f64::INFINITY),
        ],
        names,
        full,
        x,
    )
}

fn stokes_terminal_velocity_dual(
    x: [f64; 5],
    sd: [f64; 5],
    l: &[[f64; 5]; 5],
    names: [&'static str; 5],
    full: bool,
) -> Core<5> {
    uncertain::guard_difference(x, sd, *l, names, (1, 2), full)?;
    let [d, rp, rf, mu, g] = Dual::vars(x);
    let v = g * d * (d / mu) * (rp - rf).abs().k(1.0 / 18.0);
    let re = rf * v * d / mu;
    let spread = uncertain::std_of(sd, re.d, *l, names)?;
    let warning = uncertain::near(re.v, spread, 0.0, STOKES_RE_MAX, "diameter");
    Ok((v, warning))
}

#[rustfmt::skip]
#[path = "generated/terminal.rs"]
mod forms;
pub use forms::*;
