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
/// names its input. An output without a single finite derivative is unavailable.
/// Precision: derivatives use f64, rounded once for f32 results.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{non_newtonian::power_law_particle_reynolds_number_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = power_law_particle_reynolds_number_u(m(0.1), m(0.01), m(1000.0), m(10.0), m(0.8)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_particle_reynolds_number_propagate`]
///
/// # References
///
/// Same method as `power_law_particle_reynolds_number`; its sources are listed there.
pub fn power_law_particle_reynolds_number_u<T: Float>(
    velocity: Measured<T>,
    diameter: Measured<T>,
    rho_fluid: Measured<T>,
    consistency: Measured<T>,
    flow_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [velocity, diameter, rho_fluid, consistency, flow_index];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(power_law_particle_reynolds_number_propagation(values, sd, None, false)?.output)
}

/// The power law particle reynolds number with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number_propagate;
/// let p = power_law_particle_reynolds_number_propagate([0.1, 0.01, 1000.0, 10.0, 0.8], [0.001, 0.0001, 10.0, 0.1, 0.008], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_particle_reynolds_number_u`]
///
/// # References
///
/// Same method as `power_law_particle_reynolds_number`; its sources are listed there.
pub fn power_law_particle_reynolds_number_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    power_law_particle_reynolds_number_propagation(values, std_dev, correlation, true)
}

fn power_law_particle_reynolds_number_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [velocity, diameter, rho_fluid, consistency, flow_index] = values;
    let value =
        power_law_particle_reynolds_number(velocity, diameter, rho_fluid, consistency, flow_index)?;
    let names = [
        "velocity",
        "diameter",
        "rho_fluid",
        "consistency",
        "flow_index",
    ];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) =
        power_law_particle_reynolds_number_dual(x, sd.map(Float::to_f64), lower, full)?;
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (f64::NEG_INFINITY, f64::INFINITY),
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

fn power_law_particle_reynolds_number_dual(
    x: [f64; 5],
    sd: [f64; 5],
    _l: [[f64; 5]; 5],
    full: bool,
) -> Core<5> {
    let [v, d, rho, k, n] = Dual::vars(x);
    let [sv, ..] = sd;
    let p = n.k(-1.0).plus(2.0);
    if p.v <= 1.0 && ((sv > 0.0 && v.v.abs() <= 2.0 * sv) || (v.v == 0.0 && full)) {
        return Err(uncertain::unavailable(
            "velocity: |velocity|^(2 - flow_index) has no single slope near zero",
        ));
    }
    Ok((rho / k * v.abs().pw(p) * d.pw(n), None))
}

/// The power law drag coefficient amu with measured inputs, in the order of [`power_law_drag_coefficient_amu`].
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
/// use ricemath_fluid_particles::{non_newtonian::power_law_drag_coefficient_amu_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = power_law_drag_coefficient_amu_u(m(0.1), m(0.8)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_drag_coefficient_amu_propagate`]
///
/// # References
///
/// Same method as `power_law_drag_coefficient_amu`; its sources are listed there.
/// - Gap: same as `power_law_drag_coefficient_amu`; source not yet in the register; no source text was read.
pub fn power_law_drag_coefficient_amu_u<T: Float>(
    re: Measured<T>,
    flow_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [re, flow_index];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(power_law_drag_coefficient_amu_propagation(values, sd, None, false)?.output)
}

/// The power law drag coefficient amu with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu_propagate;
/// let p = power_law_drag_coefficient_amu_propagate([0.1, 0.8], [0.001, 0.008], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_drag_coefficient_amu_u`]
///
/// # References
///
/// Same method as `power_law_drag_coefficient_amu`; its sources are listed there.
/// - Gap: same as `power_law_drag_coefficient_amu`; source not yet in the register; no source text was read.
pub fn power_law_drag_coefficient_amu_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    power_law_drag_coefficient_amu_propagation(values, std_dev, correlation, true)
}

fn power_law_drag_coefficient_amu_propagation<T: Float>(
    values: [T; 2],
    sd: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [re, flow_index] = values;
    let value = power_law_drag_coefficient_amu(re, flow_index)?;
    let names = ["re", "flow_index"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = power_law_drag_coefficient_amu_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, 1.0), (0.1, 1.0)],
        names,
        full,
        x,
    )
}

fn power_law_drag_coefficient_amu_dual(x: [f64; 2]) -> Pair<2> {
    let [re, n] = Dual::vars(x);
    (correction_dual(n, Factor::Amu).k(24.0) / re, None)
}

/// The power law drag coefficient kmy with measured inputs, in the order of [`power_law_drag_coefficient_kmy`].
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
/// use ricemath_fluid_particles::{non_newtonian::power_law_drag_coefficient_kmy_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = power_law_drag_coefficient_kmy_u(m(0.1), m(0.8)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_drag_coefficient_kmy_propagate`]
///
/// # References
///
/// Same method as `power_law_drag_coefficient_kmy`; its sources are listed there.
/// - Gap: same as `power_law_drag_coefficient_kmy`; source not yet in the register; no source text was read.
pub fn power_law_drag_coefficient_kmy_u<T: Float>(
    re: Measured<T>,
    flow_index: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [re, flow_index];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(power_law_drag_coefficient_kmy_propagation(values, sd, None, false)?.output)
}

/// The power law drag coefficient kmy with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy_propagate;
/// let p = power_law_drag_coefficient_kmy_propagate([0.1, 0.8], [0.001, 0.008], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_drag_coefficient_kmy_u`]
///
/// # References
///
/// Same method as `power_law_drag_coefficient_kmy`; its sources are listed there.
/// - Gap: same as `power_law_drag_coefficient_kmy`; source not yet in the register; no source text was read.
pub fn power_law_drag_coefficient_kmy_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    power_law_drag_coefficient_kmy_propagation(values, std_dev, correlation, true)
}

fn power_law_drag_coefficient_kmy_propagation<T: Float>(
    values: [T; 2],
    sd: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [re, flow_index] = values;
    let value = power_law_drag_coefficient_kmy(re, flow_index)?;
    let names = ["re", "flow_index"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = power_law_drag_coefficient_kmy_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [(0.0, 1.0), (0.1, 1.0)],
        names,
        full,
        x,
    )
}

fn power_law_drag_coefficient_kmy_dual(x: [f64; 2]) -> Pair<2> {
    let [re, n] = Dual::vars(x);
    (correction_dual(n, Factor::Kmy).k(24.0) / re, None)
}

/// The power law terminal velocity amu with measured inputs, in the order of [`power_law_terminal_velocity_amu`].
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
/// use ricemath_fluid_particles::{non_newtonian::power_law_terminal_velocity_amu_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = power_law_terminal_velocity_amu_u(m(0.001), m(2500.0), m(1000.0), m(10.0), m(0.8), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_terminal_velocity_amu_propagate`]
///
/// # References
///
/// Same method as `power_law_terminal_velocity_amu`; its sources are listed there.
/// - Gap: same as `power_law_terminal_velocity_amu`; source not yet in the register; no source text was read.
pub fn power_law_terminal_velocity_amu_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    consistency: Measured<T>,
    flow_index: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [
        diameter,
        rho_particle,
        rho_fluid,
        consistency,
        flow_index,
        g,
    ];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(power_law_terminal_velocity_amu_propagation(values, sd, None, false)?.output)
}

/// The power law terminal velocity amu with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu_propagate;
/// let p = power_law_terminal_velocity_amu_propagate([0.001, 2500.0, 1000.0, 10.0, 0.8, 9.81], [1e-05, 25.0, 10.0, 0.1, 0.008, 0.0981], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_terminal_velocity_amu_u`]
///
/// # References
///
/// Same method as `power_law_terminal_velocity_amu`; its sources are listed there.
/// - Gap: same as `power_law_terminal_velocity_amu`; source not yet in the register; no source text was read.
pub fn power_law_terminal_velocity_amu_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    power_law_terminal_velocity_amu_propagation(values, std_dev, correlation, true)
}

fn power_law_terminal_velocity_amu_propagation<T: Float>(
    values: [T; 6],
    sd: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [
        diameter,
        rho_particle,
        rho_fluid,
        consistency,
        flow_index,
        g,
    ] = values;
    let value = power_law_terminal_velocity_amu(
        diameter,
        rho_particle,
        rho_fluid,
        consistency,
        flow_index,
        g,
    )?;
    let names = [
        "diameter",
        "rho_particle",
        "rho_fluid",
        "consistency",
        "flow_index",
        "g",
    ];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let [_, p1, p2, ..] = x;
    let (dual, extra) = power_law_terminal_velocity_amu_dual(x);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (0.0, f64::INFINITY),
            (p2, f64::INFINITY),
            (0.0, p1),
            (0.0, f64::INFINITY),
            (0.1, 1.0),
            (0.0, f64::INFINITY),
        ],
        names,
        full,
        x,
    )
}

fn power_law_terminal_velocity_amu_dual(x: [f64; 6]) -> Pair<6> {
    let [d, rp, rf, k, n, g] = Dual::vars(x);
    let c = correction_dual(n, Factor::Amu);
    let base = g * (rp - rf) / k * d.pw(n.plus(1.0)) / c.k(18.0);
    (base.pw(Dual::cst(1.0) / n), None)
}

/// The power law terminal velocity kmy with measured inputs, in the order of [`power_law_terminal_velocity_kmy`].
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
/// use ricemath_fluid_particles::{non_newtonian::power_law_terminal_velocity_kmy_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = power_law_terminal_velocity_kmy_u(m(1e-3), m(2500.0), m(1000.0), m(1.0), m(0.8), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_terminal_velocity_kmy_propagate`]
///
/// # References
///
/// Same method as `power_law_terminal_velocity_kmy`; its sources are listed there.
/// - Gap: same as `power_law_terminal_velocity_kmy`; source not yet in the register; no source text was read.
pub fn power_law_terminal_velocity_kmy_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    consistency: Measured<T>,
    flow_index: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [
        diameter,
        rho_particle,
        rho_fluid,
        consistency,
        flow_index,
        g,
    ];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(power_law_terminal_velocity_kmy_propagation(values, sd, None, false)?.output)
}

/// The power law terminal velocity kmy with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy_propagate;
/// let v: [f64; 6] = [1e-3, 2500.0, 1000.0, 1.0, 0.8, 9.81];
/// let p = power_law_terminal_velocity_kmy_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`power_law_terminal_velocity_kmy_u`]
///
/// # References
///
/// Same method as `power_law_terminal_velocity_kmy`; its sources are listed there.
/// - Gap: same as `power_law_terminal_velocity_kmy`; source not yet in the register; no source text was read.
pub fn power_law_terminal_velocity_kmy_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    power_law_terminal_velocity_kmy_propagation(values, std_dev, correlation, true)
}

fn power_law_terminal_velocity_kmy_propagation<T: Float>(
    values: [T; 6],
    sd: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let [
        diameter,
        rho_particle,
        rho_fluid,
        consistency,
        flow_index,
        g,
    ] = values;
    let value = power_law_terminal_velocity_kmy(
        diameter,
        rho_particle,
        rho_fluid,
        consistency,
        flow_index,
        g,
    )?;
    let names = [
        "diameter",
        "rho_particle",
        "rho_fluid",
        "consistency",
        "flow_index",
        "g",
    ];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let [_, p1, p2, ..] = x;
    let (dual, extra) = (power_law_terminal_velocity_kmy_dual(x), None);
    uncertain::assemble(
        value,
        sd,
        dual,
        lower,
        extra,
        [
            (0.0, f64::INFINITY),
            (p2, f64::INFINITY),
            (0.0, p1),
            (0.0, f64::INFINITY),
            (0.1, 1.0),
            (0.0, f64::INFINITY),
        ],
        names,
        full,
        x,
    )
}

fn power_law_terminal_velocity_kmy_dual(x: [f64; 6]) -> Dual<6> {
    let [d, rp, rf, k, n, g] = Dual::vars(x);
    let c = correction_dual(n, Factor::Kmy);
    let base = g * (rp - rf) / k * d.pw(n.plus(1.0)) / c.k(18.0);
    base.pw(Dual::cst(1.0) / n)
}

/// The gravity yield number with measured inputs, in the order of [`gravity_yield_number`].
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
/// use ricemath_fluid_particles::{non_newtonian::gravity_yield_number_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = gravity_yield_number_u(m(5.0), m(0.5), m(2000.0), m(1000.0), m(10.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`gravity_yield_number_propagate`]
///
/// # References
///
/// Same method as `gravity_yield_number`; its sources are listed there.
pub fn gravity_yield_number_u<T: Float>(
    yield_stress: Measured<T>,
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [yield_stress, diameter, rho_particle, rho_fluid, g];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(gravity_yield_number_propagation(values, sd, None, false)?.output)
}

/// The gravity yield number with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::non_newtonian::gravity_yield_number_propagate;
/// let v: [f64; 5] = [5.0, 0.5, 2000.0, 1000.0, 10.0];
/// let p = gravity_yield_number_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`gravity_yield_number_u`]
///
/// # References
///
/// Same method as `gravity_yield_number`; its sources are listed there.
pub fn gravity_yield_number_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    gravity_yield_number_propagation(values, std_dev, correlation, true)
}

fn gravity_yield_number_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [yield_stress, diameter, rho_particle, rho_fluid, g] = values;
    let value = gravity_yield_number(yield_stress, diameter, rho_particle, rho_fluid, g)?;
    let names = ["yield_stress", "diameter", "rho_particle", "rho_fluid", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = gravity_yield_number_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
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

fn gravity_yield_number_dual(
    x: [f64; 5],
    sd: [f64; 5],
    l: &[[f64; 5]; 5],
    names: [&'static str; 5],
    full: bool,
) -> Core<5> {
    uncertain::guard_difference(x, sd, *l, names, (2, 3), full)?;
    let [ys, d, rp, rf, g] = Dual::vars(x);
    Ok((ys / (g * d * (rp - rf).abs()), None))
}

#[rustfmt::skip]
#[path = "generated/non_newtonian.rs"]
mod forms;
pub use forms::*;
