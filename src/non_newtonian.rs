//! A sphere in a non-Newtonian fluid: power-law (Ostwald-de Waele) fluids in creeping flow,
//! and the gravity yield number of a yield-stress fluid.
//!
//! The power-law fluid is `shear stress = consistency * shear rate ^ flow_index`. The drag
//! is `Cd = 24 X(n) / Re`, with `Re = rho_fluid v^(2 - n) d^n / consistency`. Two published
//! drag correction factors `X(n)` differ by up to tens of percent, so both are given:
//!
//! - `amu`: A. Acharya, R. A. Mashelkar and J. Ulbrecht, Rheologica Acta, 1976.
//! - `kmy`: Y. Kawase and M. Moo-Young, Chemical Engineering Communications, 1986.
//!
//! No source text was read (`read: none`, locator `missing`): these are the commonly quoted
//! forms. Both give `X(1) = 1` (Stokes' law). The crate accepts `0.1 <= n <= 1` and
//! `Re <= 1`; these are limits of the crate, not ranges read from the papers.

use crate::error::{Error, check_non_negative, check_positive, check_reynolds, value};
use crate::float::Float;

#[derive(Clone, Copy)]
enum Factor {
    Amu,
    Kmy,
}

fn check_flow_index<T: Float>(n: T) -> Result<(), Error> {
    check_positive("flow_index", n)?;
    if n < T::from_f64(0.1) || n > T::ONE {
        return Err(Error::OutOfRange {
            name: "flow_index",
            reason: "must be from 0.1 to 1",
        });
    }
    Ok(())
}

fn correction<T: Float>(n: T, method: Factor) -> T {
    let c = T::from_f64;
    let power = c(3.0).powf(c(1.5) * (n - T::ONE));
    let tail = (n + T::TWO) * (T::TWO * n + T::ONE);
    match method {
        Factor::Amu => {
            // The common factor n of the numerator and of n^2 is cancelled.
            let top = (((c(33.0) * n - c(63.0)) * n - c(11.0)) * n + c(97.0)) * n + c(16.0);
            power * top / (c(4.0) * n * (n + T::ONE) * tail)
        }
        Factor::Kmy => power * ((c(29.0) - c(22.0) * n) * n + T::TWO) / (n * tail),
    }
}

fn drag<T: Float>(re: T, n: T, method: Factor) -> Result<T, Error> {
    check_reynolds(re, 1.0)?;
    check_flow_index(n)?;
    value(T::from_f64(24.0) * correction(n, method) / re)
}

fn terminal<T: Float>(args: [T; 6], method: Factor) -> Result<T, Error> {
    let [diameter, rho_particle, rho_fluid, consistency, n, g] = args;
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("consistency", consistency)?;
    check_flow_index(n)?;
    check_positive("g", g)?;
    if rho_particle < rho_fluid {
        return Err(Error::InvalidInput {
            name: "rho_particle",
            reason: "must be at least the fluid density",
        });
    }
    let base = g * (rho_particle - rho_fluid) / consistency * diameter.powf(n + T::ONE)
        / (T::from_f64(18.0) * correction(n, method));
    let speed = value(base.powf(T::ONE / n))?;
    let re = rho_fluid * speed.powf(T::TWO - n) * diameter.powf(n) / consistency;
    if re > T::ONE {
        return Err(Error::OutOfRange {
            name: "diameter",
            reason: "the Reynolds number is above 1 (not creeping flow)",
        });
    }
    Ok(speed)
}

/// The particle Reynolds number in a power-law fluid,
/// `rho_fluid |velocity|^(2 - n) diameter^n / consistency`.
///
/// # Usage
///
/// SI: m/s, m, kg/m^3, consistency in Pa s^n; `flow_index` has no unit and is positive.
/// The result has no unit. `velocity` is at least 0; the other inputs are positive.
/// This is the definition of the number (commonly quoted; `read: none`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number as re;
/// // With n = 1 this is the Newtonian number.
/// assert_eq!(re(2.0_f64, 1.0, 3.0, 6.0, 1.0), Ok(1.0));
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`.
///
/// # See also
///
/// - [`power_law_drag_coefficient_amu`]: takes this number.
///
/// # References
///
/// Method: `docs/methods/non_newtonian.md`, section `power_law_particle_reynolds_number`.
pub fn power_law_particle_reynolds_number<T: Float>(
    velocity: T,
    diameter: T,
    rho_fluid: T,
    consistency: T,
    flow_index: T,
) -> Result<T, Error> {
    check_non_negative("velocity", velocity.abs())?;
    check_positive("diameter", diameter)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("consistency", consistency)?;
    check_positive("flow_index", flow_index)?;
    let speed = velocity.abs().powf(T::TWO - flow_index);
    value(rho_fluid / consistency * speed * diameter.powf(flow_index))
}

/// Creeping-flow drag coefficient in a power-law fluid, factor of Acharya and others (1976).
///
/// # Usage
///
/// `re` (power-law Reynolds number, no unit) in `(0, 1]`; `flow_index` in `[0.1, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] or [`Error::OutOfRange`] for `re` or `flow_index`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu;
/// assert_eq!(power_law_drag_coefficient_amu(0.5_f64, 1.0), Ok(48.0));
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`.
///
/// # See also
///
/// - [`power_law_drag_coefficient_kmy`]: the other factor.
///
/// # References
///
/// Method: `docs/methods/non_newtonian.md`, section `power_law_drag_coefficient_amu`.
/// - Gap: source not yet in the register; no source text was read.
pub fn power_law_drag_coefficient_amu<T: Float>(re: T, flow_index: T) -> Result<T, Error> {
    drag(re, flow_index, Factor::Amu)
}

/// Creeping-flow drag coefficient in a power-law fluid, factor of Kawase and Moo-Young (1986).
///
/// # Usage
///
/// `re` (power-law Reynolds number, no unit) in `(0, 1]`; `flow_index` in `[0.1, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] or [`Error::OutOfRange`] for `re` or `flow_index`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy;
/// assert_eq!(power_law_drag_coefficient_kmy(0.5_f64, 1.0), Ok(48.0));
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`.
///
/// # See also
///
/// - [`power_law_drag_coefficient_amu`]: the other factor.
///
/// # References
///
/// Method: `docs/methods/non_newtonian.md`, section `power_law_drag_coefficient_kmy`.
/// - Gap: source not yet in the register; no source text was read.
pub fn power_law_drag_coefficient_kmy<T: Float>(re: T, flow_index: T) -> Result<T, Error> {
    drag(re, flow_index, Factor::Kmy)
}

/// Creeping terminal velocity of a settling sphere in a power-law fluid (Acharya and others):
/// `[g (rho_particle - rho_fluid) d^(n+1) / (18 K X(n))]^(1/n)`.
///
/// # Usage
///
/// SI: m, kg/m^3, `consistency` Pa s^n, `g` m/s^2; result m/s. `flow_index` in `[0.1, 1]`,
/// `rho_particle >= rho_fluid`, and the resulting Reynolds number at most 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain, [`Error::OutOfRange`] for
/// `flow_index`, or `diameter` when the flow is not creeping; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu;
/// let v = power_law_terminal_velocity_amu(1e-3_f64, 2500.0, 1000.0, 1.0, 0.8, 9.81).unwrap();
/// assert!(v > 0.0);
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`.
///
/// # See also
///
/// - [`power_law_terminal_velocity_kmy`]: the other factor.
///
/// # References
///
/// Method: `docs/methods/non_newtonian.md`, section `power_law_terminal_velocity_amu`.
/// - Gap: source not yet in the register; no source text was read.
pub fn power_law_terminal_velocity_amu<T: Float>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    consistency: T,
    flow_index: T,
    g: T,
) -> Result<T, Error> {
    terminal(
        [
            diameter,
            rho_particle,
            rho_fluid,
            consistency,
            flow_index,
            g,
        ],
        Factor::Amu,
    )
}

/// Creeping terminal velocity of a settling sphere in a power-law fluid (Kawase and
/// Moo-Young).
///
/// # Usage
///
/// SI: m, kg/m^3, `consistency` Pa s^n, `g` m/s^2; result m/s. `flow_index` in `[0.1, 1]`,
/// `rho_particle >= rho_fluid`, and the resulting Reynolds number at most 1.
///
/// # Errors
///
/// As [`power_law_terminal_velocity_amu`].
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy;
/// let v = power_law_terminal_velocity_kmy(1e-3_f64, 2500.0, 1000.0, 1.0, 0.8, 9.81).unwrap();
/// assert!(v > 0.0);
/// ```
///
/// Precision: all arithmetic is in `T`; powers use `libm`.
///
/// # See also
///
/// - [`power_law_terminal_velocity_amu`]: the other factor.
///
/// # References
///
/// Method: `docs/methods/non_newtonian.md`, section `power_law_terminal_velocity_kmy`.
/// - Gap: source not yet in the register; no source text was read.
pub fn power_law_terminal_velocity_kmy<T: Float>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    consistency: T,
    flow_index: T,
    g: T,
) -> Result<T, Error> {
    terminal(
        [
            diameter,
            rho_particle,
            rho_fluid,
            consistency,
            flow_index,
            g,
        ],
        Factor::Kmy,
    )
}

/// The gravity yield number of a sphere, `yield_stress / (g diameter |rho_particle - rho_fluid|)`.
///
/// # Usage
///
/// SI: Pa, m, kg/m^3, m/s^2; no unit. A sphere stays suspended when the number is above a
/// critical value. Published critical values disagree, so the crate gives none: the caller
/// chooses it. The densities must differ. Commonly quoted definition (`read: none`).
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::non_newtonian::gravity_yield_number;
/// assert_eq!(gravity_yield_number(5.0_f64, 0.5, 2000.0, 1000.0, 10.0), Ok(0.001));
/// ```
///
/// Precision: all arithmetic is in `T`.
///
/// # See also
///
/// - [`power_law_particle_reynolds_number`]: for fluids without a yield stress.
///
/// # References
///
/// Method: `docs/methods/non_newtonian.md`, section `gravity_yield_number`.
pub fn gravity_yield_number<T: Float>(
    yield_stress: T,
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    g: T,
) -> Result<T, Error> {
    check_non_negative("yield_stress", yield_stress)?;
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("g", g)?;
    let drho = (rho_particle - rho_fluid).abs();
    if drho <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "rho_particle",
            reason: "must differ from the fluid density",
        });
    }
    value(yield_stress / (g * diameter * drho))
}

use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError, Warning};

type Core<const N: usize> = Result<Pair<N>, UncertainError>;
type Pair<const N: usize> = (Dual<N>, Option<Warning>);

fn correction_dual<const N: usize>(n: Dual<N>, method: Factor) -> Dual<N> {
    let power = Dual::cst(3.0).pw(n.plus(-1.0).k(1.5));
    let tail = n.plus(2.0) * n.k(2.0).plus(1.0);
    match method {
        Factor::Amu => {
            let top = (((n.k(33.0).plus(-63.0) * n).plus(-11.0) * n).plus(97.0) * n).plus(16.0);
            power * top / (n.k(4.0) * n.plus(1.0) * tail)
        }
        Factor::Kmy => power * (n.k(-22.0).plus(29.0) * n).plus(2.0) / (n * tail),
    }
}

/// The power law particle reynolds number with measured inputs, in the order of [`power_law_particle_reynolds_number`].
///
/// # Usage
/// The value has the bits of the plain result; the standard deviation is first order, in
/// the unit of the result. Warns `near_limit` when an input interval of two standard
/// deviations reaches a limit or a corner.
/// # Errors
/// Wraps nominal errors in `Plain`; a standard deviation that is negative or nonfinite
/// names its input. An outp
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 25341 bytes)
