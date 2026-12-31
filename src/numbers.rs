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
/// Give the result to [`crate::terminal_reynolds_number`] or to the minimum fluidization functions, for example [`crate::wen_yu_minimum_fluidization_reynolds`]. If you already know the speed, use [`crate::particle_reynolds_number`] instead.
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
    check_positive("g", g)?;
    let drho = (rho_particle - rho_fluid).abs();
    if drho == T::ZERO {
        return Err(Error::NoValue {
            reason: "equal densities do not define dimensionless velocity",
        });
    }
    let v = velocity.abs();
    value(scaled(&[v, v, v, rho_fluid, rho_fluid], &[g, mu, drho], 3))
}

/// Stokes number `rho_p d^2 |v| / (18 mu length)`.
/// # Usage
/// Velocity is finite and signed; diameter, particle density, dynamic viscosity and
/// characteristic length are finite and positive, in consistent units.
/// # Errors
/// [`Error::InvalidInput`] names invalid inputs; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_fluid_particles::numbers::stokes_number;
/// let value = stokes_number(0.1_f64, 1e-3, 2650.0, 1e-3, 0.01).unwrap();
/// assert!(value.is_finite() && value > 0.0);
/// ```
/// # See also
/// [`particle_reynolds_number`], [`dimensionless_velocity`].
/// Precision: scaled products/roots use `f64`, then convert to `T`; checks and density differences use `T`; transcendentals use `libm`.
///
/// # References
///
/// Method: `docs/methods/numbers.md`, section `stokes_number`.
pub fn stokes_number<T: Float>(
    velocity: T,
    diameter: T,
    rho_particle: T,
    mu: T,
    length: T,
) -> Result<T, Error> {
    check_finite("velocity", velocity)?;
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("mu", mu)?;
    check_positive("length", length)?;
    value(scaled(
        &[rho_particle, diameter, diameter, velocity.abs()],
        &[T::from_f64(18.0), mu, length],
        1,
    ))
}

/// Ferguson–Church settling law `d*^2 / (c1 + sqrt(0.75 c2 d*^3))`.
/// # Usage
/// Dimensionless diameter is finite and nonnegative; `c1` and `c2` are finite and positive.
/// # Errors
/// [`Error::InvalidInput`] names invalid inputs; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity;
/// let value = ferguson_church_dimensionless_velocity(1.0_f64, 18.0, 1.0).unwrap();
/// assert!(value.is_finite() && value > 0.0);
/// ```
/// # See also
/// [`dimensionless_diameter`], [`dimensionless_velocity`], [`FERGUSON_CHURCH_C1`].
/// Precision: scaled products/roots use `f64`, then convert to `T`; checks and density differences use `T`; transcendentals use `libm`.
/// Ferguson-Church combines the scaled terms in `T`.
///
/// # References
///
/// Method: `docs/methods/numbers.md`, section `ferguson_church_dimensionless_velocity`.
/// - Gap: source not yet in the register; no source text was read.
pub fn ferguson_church_dimensionless_velocity<T: Float>(
    d_star: T,
    c1: T,
    c2: T,
) -> Result<T, Error> {
    check_non_negative("d_star", d_star)?;
    check_positive("c1", c1)?;
    check_positive("c2", c2)?;
    if d_star == T::ZERO {
        return value(T::ZERO);
    }
    let viscous = scaled(&[d_star, d_star], &[c1], 1);
    let inertial = scaled(&[d_star], &[T::from_f64(0.75), c2], 2);
    if !viscous.is_finite() || !inertial.is_finite() {
        let resistance =
            scaled(&[c1], &[d_star, d_star], 1) + scaled(&[T::from_f64(0.75), c2], &[d_star], 2);
        return value(T::ONE / resistance);
    }
    let small = viscous.min(inertial);
    value(small / (T::ONE + small / viscous.max(inertial)))
}

// Binary exponents keep products and roots representable; f64 also preserves f32 subnormals.
fn scaled<T: Float>(numerator: &[T], denominator: &[T], degree: i32) -> T {
    let (mut mantissa, mut exponent) = (1.0, 0_i32);
    for (factors, sign) in [(numerator, 1), (denominator, -1)] {
        for &factor in factors {
            if factor == T::ZERO {
                return T::ZERO;
            }
            let (part, power) = libm::frexp(factor.to_f64());
            mantissa = if sign == 1 {
                mantissa * part
            } else {
                mantissa / part
            };
            exponent += sign * power;
        }
    }
    mantissa = libm::scalbn(mantissa, exponent.rem_euclid(degree));
    let root = Float::powf(mantissa, 1.0 / f64::from(degree));
    T::from_f64(libm::scalbn(root, exponent.div_euclid(degree)))
}

use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError, Warning};

type Core<const N: usize> = Result<(Dual<N>, Option<Warning>), UncertainError>;

const VEL: &str = "velocity: |velocity| has no single slope near zero";

/// The particle reynolds number with measured inputs, in the order of [`particle_reynolds_number`].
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
/// use ricemath_fluid_particles::{numbers::particle_reynolds_number_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = particle_reynolds_number_u(m(0.1), m(1e-3), m(1000.0), m(1e-3)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`particle_reynolds_number_propagate`]
///
/// # References
///
/// Same method as `particle_reynolds_number`; its sources are listed there.
pub fn particle_reynolds_number_u<T: Float>(
    velocity: Measured<T>,
    diameter: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [velocity, diameter, rho_fluid, mu];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(particle_reynolds_number_propagation(values, sd, None, false)?.output)
}

/// The particle reynolds number with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::numbers::particle_reynolds_number_propagate;
/// let v: [f64; 4] = [0.1, 1e-3, 1000.0, 1e-3];
/// let p = particle_reynolds_number_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`particle_reynolds_number_u`]
///
/// # References
///
/// Same method as `particle_reynolds_number`; its sources are listed there.
pub fn particle_reynolds_number_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    particle_reynolds_number_propagation(values, std_dev, correlation, true)
}

fn particle_reynolds_number_propagation<T: Float>(
    values: [T; 4],
    sd: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [velocity, diameter, rho_fluid, mu] = values;
    let value = particle_reynolds_number(velocity, diameter, rho_fluid, mu)?;
    let names = ["velocity", "diameter", "rho_fluid", "mu"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) =
        particle_reynolds_number_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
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
        ],
        names,
        full,
        x,
    )
}

fn particle_reynolds_number_dual(
    x: [f64; 4],
    sd: [f64; 4],
    _l: &[[f64; 4]; 4],
    _names: [&'static str; 4],
    full: bool,
) -> Core<4> {
    uncertain::guard_abs(x, sd, 0, full, VEL)?;
    let [v, d, rf, mu] = Dual::vars(x);
    Ok((rf * v.abs() * (d / mu), None))
}

/// The packed bed reynolds number with measured inputs, in the order of [`packed_bed_reynolds_number`].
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
/// use ricemath_fluid_particles::{numbers::packed_bed_reynolds_number_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = packed_bed_reynolds_number_u(m(0.01), m(2e-3), m(1000.0), m(1e-3), m(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`packed_bed_reynolds_number_propagate`]
///
/// # References
///
/// Same method as `packed_bed_reynolds_number`; its sources are listed there.
pub fn packed_bed_reynolds_number_u<T: Float>(
    velocity: Measured<T>,
    diameter: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    voidage: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [velocity, diameter, rho_fluid, mu, voidage];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(packed_bed_reynolds_number_propagation(values, sd, None, false)?.output)
}

/// The packed bed reynolds number with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::numbers::packed_bed_reynolds_number_propagate;
/// let v: [f64; 5] = [0.01, 2e-3, 1000.0, 1e-3, 0.5];
/// let p = packed_bed_reynolds_number_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`packed_bed_reynolds_number_u`]
///
/// # References
///
/// Same method as `packed_bed_reynolds_number`; its sources are listed there.
pub fn packed_bed_reynolds_number_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    packed_bed_reynolds_number_propagation(values, std_dev, correlation, true)
}

fn packed_bed_reynolds_number_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [velocity, diameter, rho_fluid, mu, voidage] = values;
    let value = packed_bed_reynolds_number(velocity, diameter, rho_fluid, mu, voidage)?;
    let names = ["velocity", "diameter", "rho_fluid", "mu", "voidage"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) =
        packed_bed_reynolds_number_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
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
            (0.0, 1.0),
        ],
        names,
        full,
        x,
    )
}

fn packed_bed_reynolds_number_dual(
    x: [f64; 5],
    sd: [f64; 5],
    _l: &[[f64; 5]; 5],
    _names: [&'static str; 5],
    full: bool,
) -> Core<5> {
    uncertain::guard_abs(x, sd, 0, full, VEL)?;
    let [v, d, rf, mu, e] = Dual::vars(x);
    Ok((rf * v.abs() * (d / mu) / e.k(-1.0).plus(1.0), None))
}

/// The archimedes number with measured inputs, in the order of [`archimedes_number`].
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
/// use ricemath_fluid_particles::{numbers::archimedes_number_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = archimedes_number_u(m(1e-4), m(2650.0), m(1000.0), m(1e-3), m(9.80665)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`archimedes_number_propagate`]
///
/// # References
///
/// Same method as `archimedes_number`; its sources are listed there.
pub fn archimedes_number_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter, rho_particle, rho_fluid, mu, g];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(archimedes_number_propagation(values, sd, None, false)?.output)
}

/// The archimedes number with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::numbers::archimedes_number_propagate;
/// let v: [f64; 5] = [1e-4, 2650.0, 1000.0, 1e-3, 9.80665];
/// let p = archimedes_number_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`archimedes_number_u`]
///
/// # References
///
/// Same method as `archimedes_number`; its sources are listed there.
pub fn archimedes_number_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    archimedes_number_propagation(values, std_dev, correlation, true)
}

fn archimedes_number_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [diameter, rho_particle, rho_fluid, mu, g] = values;
    let value = archimedes_number(diameter, rho_particle, rho_fluid, mu, g)?;
    let names = ["diameter", "rho_particle", "rho_fluid", "mu", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = archimedes_number_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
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

fn archimedes_number_dual(
    x: [f64; 5],
    sd: [f64; 5],
    l: &[[f64; 5]; 5],
    names: [&'static str; 5],
    full: bool,
) -> Core<5> {
    uncertain::guard_difference(x, sd, *l, names, (1, 2), full)?;
    let [d, rp, rf, mu, g] = Dual::vars(x);
    let q = d / mu;
    Ok((g * d * rf * (rp - rf).abs() * q * q, None))
}

/// The dimensionless diameter with measured inputs, in the order of [`dimensionless_diameter`].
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
/// use ricemath_fluid_particles::{numbers::dimensionless_diameter_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = dimensionless_diameter_u(m(1e-3), m(2650.0), m(1000.0), m(1e-3), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`dimensionless_diameter_propagate`]
///
/// # References
///
/// Same method as `dimensionless_diameter`; its sources are listed there.
pub fn dimensionless_diameter_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter, rho_particle, rho_fluid, mu, g];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(dimensionless_diameter_propagation(values, sd, None, false)?.output)
}

/// The dimensionless diameter with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::numbers::dimensionless_diameter_propagate;
/// let v: [f64; 5] = [1e-3, 2650.0, 1000.0, 1e-3, 9.81];
/// let p = dimensionless_diameter_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`dimensionless_diameter_u`]
///
/// # References
///
/// Same method as `dimensionless_diameter`; its sources are listed there.
pub fn dimensionless_diameter_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    dimensionless_diameter_propagation(values, std_dev, correlation, true)
}

fn dimensionless_diameter_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [diameter, rho_particle, rho_fluid, mu, g] = values;
    let value = dimensionless_diameter(diameter, rho_particle, rho_fluid, mu, g)?;
    let names = ["diameter", "rho_particle", "rho_fluid", "mu", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = dimensionless_diameter_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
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

fn dimensionless_diameter_dual(
    x: [f64; 5],
    sd: [f64; 5],
    l: &[[f64; 5]; 5],
    names: [&'static str; 5],
    full: bool,
) -> Core<5> {
    uncertain::guard_difference(x, sd, *l, names, (1, 2), full)?;
    let [d, rp, rf, mu, g] = Dual::vars(x);
    let base = g * rf * (rp - rf).abs() / (mu * mu);
    Ok((d * base.pw(Dual::cst(1.0 / 3.0)), None))
}

/// The dimensionless velocity with measured inputs, in the order of [`dimensionless_velocity`].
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
/// use ricemath_fluid_particles::{numbers::dimensionless_velocity_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = dimensionless_velocity_u(m(0.1), m(2650.0), m(1000.0), m(1e-3), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`dimensionless_velocity_propagate`]
///
/// # References
///
/// Same method as `dimensionless_velocity`; its sources are listed there.
pub fn dimensionless_velocity_u<T: Float>(
    velocity: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [velocity, rho_particle, rho_fluid, mu, g];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(dimensionless_velocity_propagation(values, sd, None, false)?.output)
}

/// The dimensionless velocity with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::numbers::dimensionless_velocity_propagate;
/// let v: [f64; 5] = [0.1, 2650.0, 1000.0, 1e-3, 9.81];
/// let p = dimensionless_velocity_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`dimensionless_velocity_u`]
///
/// # References
///
/// Same method as `dimensionless_velocity`; its sources are listed there.
pub fn dimensionless_velocity_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    dimensionless_velocity_propagation(values, std_dev, correlation, true)
}

fn dimensionless_velocity_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [velocity, rho_particle, rho_fluid, mu, g] = values;
    let value = dimensionless_velocity(velocity, rho_particle, rho_fluid, mu, g)?;
    let names = ["velocity", "rho_particle", "rho_fluid", "mu", "g"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = dimensionless_velocity_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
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

fn dimensionless_velocity_dual(
    x: [f64; 5],
    sd: [f64; 5],
    l: &[[f64; 5]; 5],
    names: [&'static str; 5],
    full: bool,
) -> Core<5> {
    uncertain::guard_abs(x, sd, 0, full, VEL)?;
    uncertain::guard_difference(x, sd, *l, names, (1, 2), full)?;
    let [v, rp, rf, mu, g] = Dual::vars(x);
    let base = rf * rf / (g * mu * (rp - rf).abs());
    Ok((v.abs() * base.pw(Dual::cst(1.0 / 3.0)), None))
}

/// The stokes number with measured inputs, in the order of [`stokes_number`].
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
/// use ricemath_fluid_particles::{numbers::stokes_number_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = stokes_number_u(m(0.1), m(1e-3), m(2650.0), m(1e-3), m(0.01)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`stokes_number_propagate`]
///
/// # References
///
/// Same method as `stokes_number`; its sources are listed there.
pub fn stokes_number_u<T: Float>(
    velocity: Measured<T>,
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    mu: Measured<T>,
    length: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [velocity, diameter, rho_particle, mu, length];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(stokes_number_propagation(values, sd, None, false)?.output)
}

/// The stokes number with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::numbers::stokes_number_propagate;
/// let v: [f64; 5] = [0.1, 1e-3, 2650.0, 1e-3, 0.01];
/// let p = stokes_number_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`stokes_number_u`]
///
/// # References
///
/// Same method as `stokes_number`; its sources are listed there.
pub fn stokes_number_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    stokes_number_propagation(values, std_dev, correlation, true)
}

fn stokes_number_propagation<T: Float>(
    values: [T; 5],
    sd: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [velocity, diameter, rho_particle, mu, length] = values;
    let value = stokes_number(velocity, diameter, rho_particle, mu, length)?;
    let names = ["velocity", "diameter", "rho_particle", "mu", "length"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = stokes_number_dual(x, sd.map(Float::to_f64), &lower, names, full)?;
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

fn stokes_number_dual(
    x: [f64; 5],
    sd: [f64; 5],
    _l: &[[f64; 5]; 5],
    _names: [&'static str; 5],
    full: bool,
) -> Core<5> {
    uncertain::guard_abs(x, sd, 0, full, VEL)?;
    let [v, d, rp, mu, len] = Dual::vars(x);
    Ok((rp * d * d * v.abs() / (mu * len).k(18.0), None))
}

/// The ferguson church dimensionless velocity with measured inputs, in the order of [`ferguson_church_dimensionless_velocity`].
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
/// use ricemath_fluid_particles::{numbers::ferguson_church_dimensionless_velocity_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = ferguson_church_dimensionless_velocity_u(m(1.0), m(18.0), m(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`ferguson_church_dimensionless_velocity_propagate`]
///
/// # References
///
/// Same method as `ferguson_church_dimensionless_velocity`; its sources are listed there.
/// - Gap: same as `ferguson_church_dimensionless_velocity`; source not yet in the register; no source text was read.
pub fn ferguson_church_dimensionless_velocity_u<T: Float>(
    d_star: Measured<T>,
    c1: Measured<T>,
    c2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [d_star, c1, c2];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(ferguson_church_dimensionless_velocity_propagation(values, sd, None, false)?.output)
}

/// The ferguson church dimensionless velocity with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity_propagate;
/// let v: [f64; 3] = [1.0, 18.0, 1.0];
/// let p = ferguson_church_dimensionless_velocity_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`ferguson_church_dimensionless_velocity_u`]
///
/// # References
///
/// Same method as `ferguson_church_dimensionless_velocity`; its sources are listed there.
/// - Gap: same as `ferguson_church_dimensionless_velocity`; source not yet in the register; no source text was read.
pub fn ferguson_church_dimensionless_velocity_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    ferguson_church_dimensionless_velocity_propagation(values, std_dev, correlation, true)
}

fn ferguson_church_dimensionless_velocity_propagation<T: Float>(
    values: [T; 3],
    sd: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d_star, c1, c2] = values;
    let value = ferguson_church_dimensionless_velocity(d_star, c1, c2)?;
    let names = ["d_star", "c1", "c2"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = (ferguson_church_dimensionless_velocity_dual(x), None);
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
        ],
        names,
        full,
        x,
    )
}

fn ferguson_church_dimensionless_velocity_dual(x: [f64; 3]) -> Dual<3> {
    let [d, c1, c2] = Dual::vars(x);
    if d.v == 0.0 {
        return Dual::cst(0.0);
    }
    (d * d) / (c1 + (c2.k(0.75) * d * d * d).sqrt())
}

#[rustfmt::skip]
#[path = "generated/numbers.rs"]
mod forms;
pub use forms::*;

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
