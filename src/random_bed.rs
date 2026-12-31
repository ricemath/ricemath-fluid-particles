//! Mean voidage of a random packed bed of equal spheres in a cylinder, with the wall effect.
//!
//! Commonly quoted forms; no source text was read (`read: none`, locator `missing`):
//! R. Jeschar, Archiv fuer das Eisenhuettenwesen, 1964; A. G. Dixon, Canadian Journal of
//! Chemical Engineering, 1988. The input range `0 < d/D <= 0.5` is a limit of the crate.

use crate::error::{Error, check_positive};
use crate::float::Float;

fn check_ratio<T: Float>(ratio: T) -> Result<(), Error> {
    check_positive("diameter_ratio", ratio)?;
    if ratio > T::HALF {
        return Err(Error::OutOfRange {
            name: "diameter_ratio",
            reason: "must be at most 0.5",
        });
    }
    Ok(())
}

/// Voidage of a random bed of spheres by Jeschar: `0.375 + 0.34 d/D`.
///
/// # Usage
///
/// `diameter_ratio` is particle diameter over vessel diameter, in `(0, 0.5]`; no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] or [`Error::OutOfRange`] `"diameter_ratio"`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar;
/// assert!((random_bed_voidage_jeschar(0.1_f64).unwrap() - 0.409).abs() < 1e-12);
/// ```
///
/// Precision: all arithmetic is in `T`.
///
/// # See also
///
/// - [`random_bed_voidage_dixon`]
///
/// # References
///
/// Method: `docs/methods/random_bed.md`, section `random_bed_voidage_jeschar`.
/// - Gap: source not yet in the register; no source text was read.
pub fn random_bed_voidage_jeschar<T: Float>(diameter_ratio: T) -> Result<T, Error> {
    check_ratio(diameter_ratio)?;
    Ok(T::from_f64(0.375) + T::from_f64(0.34) * diameter_ratio)
}

/// Voidage of a random bed of spheres by Dixon: `0.4 + 0.05 d/D + 0.412 (d/D)^2`.
///
/// # Usage
///
/// `diameter_ratio` is particle diameter over vessel diameter, in `(0, 0.5]`; no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] or [`Error::OutOfRange`] `"diameter_ratio"`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::random_bed::random_bed_voidage_dixon;
/// assert!((random_bed_voidage_dixon(0.5_f64).unwrap() - 0.528).abs() < 1e-12);
/// ```
///
/// Precision: all arithmetic is in `T`.
///
/// # See also
///
/// - [`random_bed_voidage_jeschar`]
///
/// # References
///
/// Method: `docs/methods/random_bed.md`, section `random_bed_voidage_dixon`.
/// - Gap: source not yet in the register; no source text was read.
pub fn random_bed_voidage_dixon<T: Float>(diameter_ratio: T) -> Result<T, Error> {
    check_ratio(diameter_ratio)?;
    let linear = T::from_f64(0.05) + T::from_f64(0.412) * diameter_ratio;
    Ok(T::from_f64(0.4) + linear * diameter_ratio)
}

use crate::uncertain::{self, Dual, Measured, Propagated, Uncertain, UncertainError};

/// The random bed voidage jeschar with measured inputs, in the order of [`random_bed_voidage_jeschar`].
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
/// use ricemath_fluid_particles::{random_bed::random_bed_voidage_jeschar_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = random_bed_voidage_jeschar_u(m(0.3)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`random_bed_voidage_jeschar_propagate`]
///
/// # References
///
/// Same method as `random_bed_voidage_jeschar`; its sources are listed there.
/// - Gap: same as `random_bed_voidage_jeschar`; source not yet in the register; no source text was read.
pub fn random_bed_voidage_jeschar_u<T: Float>(
    diameter_ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter_ratio];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(random_bed_voidage_jeschar_propagation(values, sd, None, false)?.output)
}

/// The random bed voidage jeschar with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar_propagate;
/// let v: [f64; 1] = [0.3];
/// let p = random_bed_voidage_jeschar_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`random_bed_voidage_jeschar_u`]
///
/// # References
///
/// Same method as `random_bed_voidage_jeschar`; its sources are listed there.
/// - Gap: same as `random_bed_voidage_jeschar`; source not yet in the register; no source text was read.
pub fn random_bed_voidage_jeschar_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    random_bed_voidage_jeschar_propagation(values, std_dev, correlation, true)
}

fn random_bed_voidage_jeschar_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [diameter_ratio] = values;
    let value = random_bed_voidage_jeschar(diameter_ratio)?;
    let names = ["diameter_ratio"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = (random_bed_voidage_jeschar_dual(x), None);
    uncertain::assemble(
        value,
        sd,
        (dual, extra),
        lower,
        [(0.0, 0.5)],
        names,
        full,
        x,
    )
}

fn random_bed_voidage_jeschar_dual(x: [f64; 1]) -> Dual<1> {
    let [r] = Dual::vars(x);
    r.k(0.34).plus(0.375)
}

/// The random bed voidage dixon with measured inputs, in the order of [`random_bed_voidage_dixon`].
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
/// use ricemath_fluid_particles::{random_bed::random_bed_voidage_dixon_u, uncertain::Measured};
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = random_bed_voidage_dixon_u(m(0.3)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
/// # See also
/// [`random_bed_voidage_dixon_propagate`]
///
/// # References
///
/// Same method as `random_bed_voidage_dixon`; its sources are listed there.
/// - Gap: same as `random_bed_voidage_dixon`; source not yet in the register; no source text was read.
pub fn random_bed_voidage_dixon_u<T: Float>(
    diameter_ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let inputs = [diameter_ratio];
    let values = inputs.map(|x| x.value());
    let sd = inputs.map(|x| x.std_dev());
    Ok(random_bed_voidage_dixon_propagation(values, sd, None, false)?.output)
}

/// The random bed voidage dixon with the full gradient and optional correlations in plain-input order.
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
/// use ricemath_fluid_particles::random_bed::random_bed_voidage_dixon_propagate;
/// let v: [f64; 1] = [0.3];
/// let p = random_bed_voidage_dixon_propagate(v, v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
/// # See also
/// [`random_bed_voidage_dixon_u`]
///
/// # References
///
/// Same method as `random_bed_voidage_dixon`; its sources are listed there.
/// - Gap: same as `random_bed_voidage_dixon`; source not yet in the register; no source text was read.
pub fn random_bed_voidage_dixon_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    random_bed_voidage_dixon_propagation(values, std_dev, correlation, true)
}

fn random_bed_voidage_dixon_propagation<T: Float>(
    values: [T; 1],
    sd: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [diameter_ratio] = values;
    let value = random_bed_voidage_dixon(diameter_ratio)?;
    let names = ["diameter_ratio"];
    uncertain::check_sd(sd, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let (dual, extra) = (random_bed_voidage_dixon_dual(x), None);
    uncertain::assemble(
        value,
        sd,
        (dual, extra),
        lower,
        [(0.0, 0.5)],
        names,
        full,
        x,
    )
}

fn random_bed_voidage_dixon_dual(x: [f64; 1]) -> Dual<1> {
    let [r] = Dual::vars(x);
    (r.k(0.412).plus(0.05) * r).plus(0.4)
}

#[rustfmt::skip]
#[path = "generated/random_bed.rs"]
mod forms;
pub use forms::*;
