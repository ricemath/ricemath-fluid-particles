//! The drag coefficient of a non-spherical particle from its sphericity: the correlations of
//! Haider and Levenspiel and of Ganser (isometric particles).
//!
//! Row `DRAG-NON-SPHERICAL`. Spec: `spec/drag_shape.yaml`; tests: `tests/drag_shape.rs`.
//!
//! Public items (the spec holds the formula, input rules, citations and routes):
//!
//! ```text
//! pub const HAIDER_LEVENSPIEL_SHAPE_RE_MAX: f64 = 2.6e5;
//! pub const HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN: f64 = 0.026;
//! pub const GANSER_RE_MAX: f64 = 1e5;
//! pub const GANSER_SPHERICITY_MIN: f64 = 0.1;
//! pub fn haider_levenspiel_shape_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error>
//! pub fn ganser_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error>
//! ```
//!
//! `re` is the Reynolds number with the diameter of the sphere of the same volume;
//! `sphericity` is the surface of that sphere over the surface of the particle.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in this order: `crate::error::check_reynolds(re, <NAME>_RE_MAX)`; then
//! `sphericity`: not finite, at most 0 or above 1 is `Error::InvalidInput { name:
//! "sphericity", .. }`; below the `<NAME>_SPHERICITY_MIN` constant (converted with
//! `T::from_f64`) is `Error::OutOfRange { name: "sphericity", .. }`. Each result goes through
//! `crate::error::value`. Every coefficient is `T::from_f64(<decimal>)`.
//!
//! Method (design point C7 of `PLAN.md`), `p` is the sphericity, `^` is `Float::powf`, each
//! polynomial in Horner form exactly as written:
//!
//! ```text
//! Haider-Levenspiel: A = exp(2.3288 + p * (-6.4581 + p * 2.4486))
//!                    B = 0.0964 + 0.5565 * p
//!                    C = exp(4.905 + p * (-13.8944 + p * (18.4222 + p * -10.2599)))
//!                    D = exp(1.4681 + p * (12.2584 + p * (-20.7322 + p * 15.8855)))
//!                    Cd = (24 / re) * (1 + A * re^B) + C * re / (re + D)
//! Ganser:            w = sqrt(p);  k1 = 3 * w / (w + 2)
//!                    k2 = 10^(1.8148 * (-log10(p))^0.5743)      (k2 = 1 at p = 1)
//!                    r = re * k1 * k2
//!                    Cd = k2 * ((24 / r) * (1 + 0.1118 * r^0.6567) + 0.4305 * r / (r + 3305))
//! ```
//!
//! The Ganser factors are the isometric forms without a wall: `k1 = (1/3 + 2/3 p^-1/2)^-1`
//! (the Stokes shape factor) and `k2` (the Newton shape factor). At `p = 1` the term
//! `-log10(1)` is `-0.0` and `powf(-0.0, 0.5743)` is `0`, so `k2 = 1`.

use crate::drag_basic::{STOKES_RE_MAX, stokes_drag_coefficient};
use crate::error::{Error, check_non_negative, check_positive, check_reynolds, value};
use crate::float::Float;

mod uncertain_part;
use crate::terminal::stokes_terminal_velocity;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError};

/// Hadamard–Rybczynski viscosity correction for a fluid sphere: `(2 + 3 kappa)/(3 (1 + kappa))`.
///
/// # Usage
///
/// `viscosity_ratio` is the internal to external dynamic viscosity ratio, finite and >= 0.
/// All quantities are dimensionless. The mathematical factor tends from 2/3 to 1;
/// finite-precision rounding can return exactly 1 at large finite contrast.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite or negative ratio; [`Error::NoValue`] if the
/// result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor;
/// assert_eq!(hadamard_rybczynski_factor(0.0_f64), Ok(2.0 / 3.0));
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_drag_coefficient`], [`hadamard_rybczynski_terminal_velocity`].
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/drag_shape.md`, section `hadamard_rybczynski_factor`.
///
/// - Hadamard, J. (1911), Mouvement permanent lent d'une sphere liquide et visqueuse dans un liquide visqueux. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Rybczynski, W. (1911), Uber die fortschreitende Bewegung einer flussigen Kugel in einem zahen Medium. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_factor<T: Float>(viscosity_ratio: T) -> Result<T, Error> {
    check_non_negative("viscosity_ratio", viscosity_ratio)?;
    // f = (2/3 + kappa)/(1 + kappa); no product with kappa, so it stays finite up to MAX.
    value((T::TWO / T::from_f64(3.0) + viscosity_ratio) / (T::ONE + viscosity_ratio))
}

/// Hadamard–Rybczynski drag coefficient: the viscosity factor times Stokes' sphere coefficient.
///
/// # Usage
///
/// All inputs and the result are dimensionless. `re` is finite in `(0, 1]`;
/// `viscosity_ratio` is finite and >= 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs, [`Error::OutOfRange`] for `re > 1`, and
/// [`Error::NoValue`] if the coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient;
/// assert_eq!(hadamard_rybczynski_drag_coefficient(0.5_f64, 0.0), Ok(32.0));
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_factor`], [`crate::stokes_drag_coefficient`].
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/drag_shape.md`, section `hadamard_rybczynski_drag_coefficient`.
///
/// - Hadamard, J. (1911), Mouvement permanent lent d'une sphere liquide et visqueuse dans un liquide visqueux. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Rybczynski, W. (1911), Uber die fortschreitende Bewegung einer flussigen Kugel in einem zahen Medium. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_drag_coefficient<T: Float>(
    re: T,
    viscosity_ratio: T,
) -> Result<T, Error> {
    check_reynolds(re, STOKES_RE_MAX)?;
    let factor = hadamard_rybczynski_factor(viscosity_ratio)?;
    value(factor * stokes_drag_coefficient(re)?)
}

/// Hadamard–Rybczynski terminal velocity of a bubble or drop, with a Stokes-range check.
///
/// # Usage
///
/// Use consistent units: diameter (m), densities (kg/m^3), external `mu` and internal
/// `mu_particle` dynamic viscosities (Pa s), and gravity (m/s^2). All are finite;
/// diameter, densities, `mu` and gravity are positive; `mu_particle` may be zero.
/// Equal densities give zero. The returned speed is a magnitude (m/s in SI).
/// The internal/external viscosity ratio is dimensionless; overflow of that ratio
/// uses the rigid-sphere limit (factor 1).
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid inputs; [`Error::OutOfRange`] on `re` when the
/// resulting particle Reynolds number exceeds 1; [`Error::NoValue`] if the speed is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity;
/// assert!(hadamard_rybczynski_terminal_velocity(1e-4_f64, 1000.01, 1000.0, 1e-3, 0.0, 9.81).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// [`crate::stokes_terminal_velocity`], [`hadamard_rybczynski_drag_coefficient`].
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # References
///
/// Method: `docs/methods/drag_shape.md`, section `hadamard_rybczynski_terminal_velocity`.
///
/// - Hadamard, J. (1911), Mouvement permanent lent d'une sphere liquide et visqueuse dans un liquide visqueux. Role: formula. Locator: missing. Read: not read; the text was not available.
/// - Rybczynski, W. (1911), Uber die fortschreitende Bewegung einer flussigen Kugel in einem zahen Medium. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_terminal_velocity<T: Float>(
    diameter: T,
    rho_particle: T,
    rho_fluid: T,
    mu: T,
    mu_particle: T,
    g: T,
) -> Result<T, Error> {
    check_positive("diameter", diameter)?;
    check_positive("rho_particle", rho_particle)?;
    check_positive("rho_fluid", rho_fluid)?;
    check_positive("mu", mu)?;
    check_non_negative("mu_particle", mu_particle)?;
    check_positive("g", g)?;
    let ratio = mu_particle / mu;
    // A ratio above the largest finite number is the rigid-sphere limit, factor 1.
    let factor = if ratio.is_finite() {
        hadamard_rybczynski_factor(ratio)?
    } else {
        T::ONE
    };
    let stokes_speed = stokes_terminal_velocity(diameter, rho_particle, rho_fluid, mu, g)?;
    let speed = stokes_speed / factor;
    let re = rho_fluid * speed * diameter / mu;
    if re > T::from_f64(STOKES_RE_MAX) {
        return Err(Error::OutOfRange {
            name: "re",
            reason: "the particle Reynolds number is above the range of Stokes' law",
        });
    }
    value(speed)
}

/// Upper Reynolds number of the Haider-Levenspiel shape range, a crate choice.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const HAIDER_LEVENSPIEL_SHAPE_RE_MAX: f64 = 2.6e5;
/// Lower sphericity of the Haider-Levenspiel shape range, a crate choice.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN: f64 = 0.026;
/// Upper Reynolds number of the Ganser range, a crate choice.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const GANSER_RE_MAX: f64 = 1e5;
/// Lower sphericity of the Ganser range, a crate choice.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const GANSER_SPHERICITY_MIN: f64 = 0.1;

/// Checks the physical domain before the stated lower sphericity bound.
fn check_sphericity<T: Float>(sphericity: T, minimum: f64) -> Result<(), Error> {
    if !sphericity.is_finite() || sphericity <= T::ZERO || sphericity > T::ONE {
        return Err(Error::InvalidInput {
            name: "sphericity",
            reason: "must be finite, greater than 0 and at most 1",
        });
    }
    if sphericity < T::from_f64(minimum) {
        return Err(Error::OutOfRange {
            name: "sphericity",
            reason: "below the lower end of the stated range of the correlation",
        });
    }
    Ok(())
}

/// Gives the drag on a grain that is not round, when you know its sphericity.
///
/// Haider-Levenspiel drag coefficient: `Cd = (24/re)(1 + A re^B) + C re/(re + D)`.
/// The coefficients `A`, `B`, `C` and `D` are the sphericity polynomials in the module doc.
///
/// # Usage
///
/// Use for a non-spherical particle of known sphericity, including a low one.
/// `re` (no unit) uses the equal-volume sphere diameter, `0 < re <=` [`HAIDER_LEVENSPIEL_SHAPE_RE_MAX`] (2.6e5).
/// `sphericity` is that sphere's surface over the particle's surface, at most 1 and
/// at least [`HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN`] (0.026). Do not pass the inverse ratio or a percentage.
/// `re` is checked first, then `sphericity`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is not finite or not above 0, or `sphericity` is not
///   finite or not in `(0, 1]`.
/// - [`Error::OutOfRange`]: `re` is above [`HAIDER_LEVENSPIEL_SHAPE_RE_MAX`], or `sphericity` is below
///   [`HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN`].
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::haider_levenspiel_shape_drag_coefficient;
/// let rough = haider_levenspiel_shape_drag_coefficient(100.0_f64, 0.7).unwrap();
/// let sphere = haider_levenspiel_shape_drag_coefficient(100.0_f64, 1.0).unwrap();
/// assert!(rough > sphere);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// For a sphere (sphericity 1), compare [`crate::haider_levenspiel_drag_coefficient`]. For a grain with about equal size in all directions, [`crate::ganser_drag_coefficient`] is another choice. Use the result in [`crate::terminal_velocity`] through [`crate::drag_coefficient`].
/// The method is described in the article [Sphericity](https://en.wikipedia.org/wiki/Sphericity).
///
/// # See also
///
/// - [`ganser_drag_coefficient`]: isometric particles, narrower ranges.
/// - [`haider_levenspiel_drag_coefficient`](crate::haider_levenspiel_drag_coefficient): the sphere form, no sphericity.
///
/// # References
///
/// Method: `docs/methods/drag_shape.md`, section `haider_levenspiel_shape_drag_coefficient`.
///
/// - Haider, A.; Levenspiel, O. (1989), Drag coefficient and terminal velocity of spherical and nonspherical particles. Powder Technology 58(1), 63-70. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn haider_levenspiel_shape_drag_coefficient<T: Float>(
    re: T,
    sphericity: T,
) -> Result<T, Error> {
    check_reynolds(re, HAIDER_LEVENSPIEL_SHAPE_RE_MAX)?;
    check_sphericity(sphericity, HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN)?;
    let p = sphericity;
    let a = (T::from_f64(2.3288) + p * (T::from_f64(-6.4581) + p * T::from_f64(2.4486))).exp();
    let b = T::from_f64(0.0964) + T::from_f64(0.5565) * p;
    let c = (T::from_f64(4.905)
        + p * (T::from_f64(-13.8944) + p * (T::from_f64(18.4222) + p * T::from_f64(-10.2599))))
    .exp();
    let d = (T::from_f64(1.4681)
        + p * (T::from_f64(12.2584) + p * (T::from_f64(-20.7322) + p * T::from_f64(15.8855))))
    .exp();
    value((T::from_f64(24.0) / re) * (T::ONE + a * re.powf(b)) + c * re / (re + d))
}

/// Gives the drag on a grain of about equal size in all directions (such as a cube or a rounded stone), when you know its sphericity.
///
/// Ganser drag coefficient for an isometric particle:
/// `Cd = k2 [(24/r)(1 + 0.1118 r^0.6567) + 0.4305 r/(r + 3305)]`,
/// where `r = re k1 k2`, `k1 = 3 sqrt(p)/(sqrt(p) + 2)` and
/// `k2 = 10^(1.8148 (-log10(p))^0.5743)`, with `p = sphericity`.
///
/// # Usage
///
/// Use for an isometric non-spherical particle, without a wall correction.
/// `re` (no unit) uses the equal-volume sphere diameter, `0 < re <=` [`GANSER_RE_MAX`] (1e5).
/// `sphericity` is that sphere's surface over the particle's surface, at most 1 and
/// at least [`GANSER_SPHERICITY_MIN`] (0.1). Do not pass the inverse ratio or a percentage.
/// `re` is checked first, then `sphericity`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is not finite or not above 0, or `sphericity` is not
///   finite or not in `(0, 1]`.
/// - [`Error::OutOfRange`]: `re` is above [`GANSER_RE_MAX`], or `sphericity` is below
///   [`GANSER_SPHERICITY_MIN`].
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::ganser_drag_coefficient;
/// let rough = ganser_drag_coefficient(100.0_f64, 0.7).unwrap();
/// let sphere = ganser_drag_coefficient(100.0_f64, 1.0).unwrap();
/// assert!(rough > sphere);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// For another shape fit, see [`crate::haider_levenspiel_shape_drag_coefficient`]. To use it inside [`crate::settling_velocity`], choose `DragLaw::Ganser`.
/// The method is described in the article [Sphericity](https://en.wikipedia.org/wiki/Sphericity).
///
/// # See also
///
/// - [`haider_levenspiel_shape_drag_coefficient`]: wider `re` and sphericity ranges.
/// - [`clift_gauvin_drag_coefficient`](crate::clift_gauvin_drag_coefficient): a fit for a sphere.
///
/// # References
///
/// Method: `docs/methods/drag_shape.md`, section `ganser_drag_coefficient`.
///
/// - Ganser, G. H. (1993), A rational approach to drag prediction of spherical and nonspherical particles. Powder Technology 77(2), 143-152. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn ganser_drag_coefficient<T: Float>(re: T, sphericity: T) -> Result<T, Error> {
    check_reynolds(re, GANSER_RE_MAX)?;
    check_sphericity(sphericity, GANSER_SPHERICITY_MIN)?;
    let w = sphericity.sqrt();
    let k1 = T::from_f64(3.0) * w / (w + T::TWO);
    let k2 = T::from_f64(10.0)
        .powf(T::from_f64(1.8148) * (-sphericity.log10()).powf(T::from_f64(0.5743)));
    let r = re * k1 * k2;
    value(
        k2 * ((T::from_f64(24.0) / r)
            * (T::ONE + T::from_f64(0.1118) * r.powf(T::from_f64(0.6567)))
            + T::from_f64(0.4305) * r / (r + T::from_f64(3305.0))),
    )
}

/// Upper Reynolds number of the Holzer-Sommerfeld range, a crate choice.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const HOLZER_SOMMERFELD_RE_MAX: f64 = 3e5;
/// Upper Reynolds number of the Tran-Cong range, a crate choice.
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const TRAN_CONG_RE_MAX: f64 = 1500.0;

/// Checks that a shape factor is finite and in `(0, 1]`.
fn check_unit_factor<T: Float>(x: T, name: &'static str) -> Result<(), Error> {
    if !x.is_finite() || x <= T::ZERO || x > T::ONE {
        return Err(Error::InvalidInput {
            name,
            reason: "must be finite, greater than 0 and at most 1",
        });
    }
    Ok(())
}

/// Holzer-Sommerfeld drag coefficient from two sphericities:
/// `Cd = 8/(re sqrt(pc)) + 16/(re sqrt(p)) + 3/(sqrt(re) p^0.75) + 0.42 10^(0.4 (-log10 p)^0.2)/pc`,
/// with `p = sphericity` and `pc = crosswise_sphericity`.
///
/// # Usage
///
/// Use for a non-spherical particle with the sphericity and the crosswise sphericity known.
/// `re` (no unit) uses the equal-volume sphere diameter, `0 < re <=` [`HOLZER_SOMMERFELD_RE_MAX`] (3e5).
/// Both sphericities are finite and in `(0, 1]`. `re` is checked first.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is not finite or not above 0, or a sphericity is not finite
///   or not in `(0, 1]`.
/// - [`Error::OutOfRange`]: `re` is above [`HOLZER_SOMMERFELD_RE_MAX`].
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient;
/// let rough = holzer_sommerfeld_drag_coefficient(100.0_f64, 0.7, 0.6).unwrap();
/// let sphere = holzer_sommerfeld_drag_coefficient(100.0_f64, 1.0, 1.0).unwrap();
/// assert!(rough > sphere);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
/// # See also
///
/// - [`ganser_drag_coefficient`]: one sphericity, isometric particles.
/// - [`tran_cong_drag_coefficient`]: area diameter and circularity.
///
/// # References
///
/// Method: `docs/methods/drag_shape.md`, section `holzer_sommerfeld_drag_coefficient`.
///
/// - Holzer, A.; Sommerfeld, M. (2008), New simple correlation formula for the drag coefficient of non-spherical particles. Powder Technology 184(3), 361-365. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn holzer_sommerfeld_drag_coefficient<T: Float>(
    re: T,
    sphericity: T,
    crosswise_sphericity: T,
) -> Result<T, Error> {
    check_reynolds(re, HOLZER_SOMMERFELD_RE_MAX)?;
    check_unit_factor(sphericity, "sphericity")?;
    check_unit_factor(crosswise_sphericity, "crosswise_sphericity")?;
    let p = sphericity;
    let pc = crosswise_sphericity;
    let shape = T::from_f64(10.0).powf(T::from_f64(0.4) * (-p.log10()).powf(T::from_f64(0.2)));
    value(
        T::from_f64(8.0) / (re * pc.sqrt())
            + T::from_f64(16.0) / (re * p.sqrt())
            + T::from_f64(3.0) / (re.sqrt() * p.powf(T::from_f64(0.75)))
            + T::from_f64(0.42) * shape / pc,
    )
}

/// Tran-Cong drag coefficient from the area diameter and the circularity:
/// `Cd = 24 r/re (1 + 0.15/sqrt(c) (r re)^0.687) + 0.42 r^2/(sqrt(c) (1 + 42500 (r re)^-1.16))`,
/// with `r = diameter_ratio` and `c = circularity`.
///
/// # Usage
///
/// Use for a non-spherical particle with the area diameter and the circularity known.
/// `re` (no unit) uses the equal-volume sphere diameter, `0 < re <=` [`TRAN_CONG_RE_MAX`] (1500).
/// `diameter_ratio` is the area diameter over the equal-volume diameter, finite and above 0.
/// `circularity` is finite and in `(0, 1]`. `re` is checked first.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is not finite or not above 0, `diameter_ratio` is not finite
///   or not above 0, or `circularity` is not finite or not in `(0, 1]`.
/// - [`Error::OutOfRange`]: `re` is above [`TRAN_CONG_RE_MAX`].
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient;
/// let cd = tran_cong_drag_coefficient(100.0_f64, 1.0, 1.0).unwrap();
/// assert!(cd > 0.0);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
/// # See also
///
/// - [`holzer_sommerfeld_drag_coefficient`]: two sphericities.
/// - [`ganser_drag_coefficient`]: one sphericity.
///
/// # References
///
/// Method: `docs/methods/drag_shape.md`, section `tran_cong_drag_coefficient`.
///
/// - Tran-Cong, S.; Gay, M.; Michaelides, E. E. (2004), Drag coefficients of irregularly shaped particles. Powder Technology 139(1), 21-32. Role: formula. Locator: missing. Read: not read; the text was not available.
///
/// Gap: the cited work was not read (read: none, locator missing).
pub fn tran_cong_drag_coefficient<T: Float>(
    re: T,
    diameter_ratio: T,
    circularity: T,
) -> Result<T, Error> {
    check_reynolds(re, TRAN_CONG_RE_MAX)?;
    if !diameter_ratio.is_finite() || diameter_ratio <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "diameter_ratio",
            reason: "must be finite and greater than 0",
        });
    }
    check_unit_factor(circularity, "circularity")?;
    let r = diameter_ratio;
    let x = r * re;
    let root = circularity.sqrt();
    value(
        T::from_f64(24.0) * r / re
            * (T::ONE + T::from_f64(0.15) / root * x.powf(T::from_f64(0.687)))
            + T::from_f64(0.42) * r * r
                / (root * (T::ONE + T::from_f64(42500.0) * x.powf(T::from_f64(-1.16)))),
    )
}

// Uncertain forms; the formulas are in the private submodule `uncertain_part`.

/// The Hadamard-Rybczynski viscosity factor with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`hadamard_rybczynski_factor`], each as one measured number. The value has the bits of the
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
/// use ricemath_fluid_particles::{drag_shape::hadamard_rybczynski_factor_u, uncertain::Measured};
/// let [viscosity_ratio] = [2.0_f64].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = hadamard_rybczynski_factor_u(viscosity_ratio).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_factor_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `hadamard_rybczynski_factor`; its sources are listed there.
///
/// Gap: same as `hadamard_rybczynski_factor`; the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_factor_u<T: Float>(
    viscosity_ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::hadamard_rybczynski_factor_u(viscosity_ratio)
}

/// The Hadamard-Rybczynski viscosity factor with the full gradient and optional correlations.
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
/// use ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor_propagate;
/// let v = [2.0_f64];
/// let p = hadamard_rybczynski_factor_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_factor_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `hadamard_rybczynski_factor`; its sources are listed there.
///
/// Gap: same as `hadamard_rybczynski_factor`; the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_factor_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    uncertain_part::hadamard_rybczynski_factor_propagate(values, std_dev, correlation)
}

/// The Hadamard-Rybczynski drag coefficient with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`hadamard_rybczynski_drag_coefficient`], each as one measured number. The value has the bits of the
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
/// use ricemath_fluid_particles::{drag_shape::hadamard_rybczynski_drag_coefficient_u, uncertain::Measured};
/// let [re, viscosity_ratio] = [0.5_f64, 2.0].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = hadamard_rybczynski_drag_coefficient_u(re, viscosity_ratio).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_drag_coefficient_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `hadamard_rybczynski_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `hadamard_rybczynski_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_drag_coefficient_u<T: Float>(
    re: Measured<T>,
    viscosity_ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::hadamard_rybczynski_drag_coefficient_u(re, viscosity_ratio)
}

/// The Hadamard-Rybczynski drag coefficient with the full gradient and optional correlations.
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
/// use ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient_propagate;
/// let v = [0.5_f64, 2.0];
/// let p = hadamard_rybczynski_drag_coefficient_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_drag_coefficient_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `hadamard_rybczynski_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `hadamard_rybczynski_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_drag_coefficient_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    uncertain_part::hadamard_rybczynski_drag_coefficient_propagate(values, std_dev, correlation)
}

/// The Hadamard-Rybczynski terminal velocity with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`hadamard_rybczynski_terminal_velocity`], each as one measured number. The value has the bits of the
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
/// use ricemath_fluid_particles::{drag_shape::hadamard_rybczynski_terminal_velocity_u, uncertain::Measured};
/// let [diameter, rho_particle, rho_fluid, mu, mu_particle, g] = [1e-4_f64, 1000.0, 1.2, 1e-3, 1.8e-5, 9.80665].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = hadamard_rybczynski_terminal_velocity_u(diameter, rho_particle, rho_fluid, mu, mu_particle, g).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_terminal_velocity_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `hadamard_rybczynski_terminal_velocity`; its sources are listed there.
///
/// Gap: same as `hadamard_rybczynski_terminal_velocity`; the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_terminal_velocity_u<T: Float>(
    diameter: Measured<T>,
    rho_particle: Measured<T>,
    rho_fluid: Measured<T>,
    mu: Measured<T>,
    mu_particle: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::hadamard_rybczynski_terminal_velocity_u(
        diameter,
        rho_particle,
        rho_fluid,
        mu,
        mu_particle,
        g,
    )
}

/// The Hadamard-Rybczynski terminal velocity with the full gradient and optional correlations.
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
/// use ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity_propagate;
/// let v = [1e-4_f64, 1000.0, 1.2, 1e-3, 1.8e-5, 9.80665];
/// let p = hadamard_rybczynski_terminal_velocity_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hadamard_rybczynski_terminal_velocity_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `hadamard_rybczynski_terminal_velocity`; its sources are listed there.
///
/// Gap: same as `hadamard_rybczynski_terminal_velocity`; the cited work was not read (read: none, locator missing).
pub fn hadamard_rybczynski_terminal_velocity_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    uncertain_part::hadamard_rybczynski_terminal_velocity_propagate(values, std_dev, correlation)
}

/// The Haider-Levenspiel drag coefficient with sphericity with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`haider_levenspiel_shape_drag_coefficient`], each as one measured number. The value has the bits of the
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
/// use ricemath_fluid_particles::{drag_shape::haider_levenspiel_shape_drag_coefficient_u, uncertain::Measured};
/// let [re, sphericity] = [10.0_f64, 0.8].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = haider_levenspiel_shape_drag_coefficient_u(re, sphericity).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`haider_levenspiel_shape_drag_coefficient_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `haider_levenspiel_shape_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `haider_levenspiel_shape_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn haider_levenspiel_shape_drag_coefficient_u<T: Float>(
    re: Measured<T>,
    sphericity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::haider_levenspiel_shape_drag_coefficient_u(re, sphericity)
}

/// The Haider-Levenspiel drag coefficient with sphericity with the full gradient and optional correlations.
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
/// use ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient_propagate;
/// let v = [10.0_f64, 0.8];
/// let p = haider_levenspiel_shape_drag_coefficient_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`haider_levenspiel_shape_drag_coefficient_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `haider_levenspiel_shape_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `haider_levenspiel_shape_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn haider_levenspiel_shape_drag_coefficient_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    uncertain_part::haider_levenspiel_shape_drag_coefficient_propagate(values, std_dev, correlation)
}

/// The Ganser drag coefficient with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`ganser_drag_coefficient`], each as one measured number. The value has the bits of the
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
/// use ricemath_fluid_particles::{drag_shape::ganser_drag_coefficient_u, uncertain::Measured};
/// let [re, sphericity] = [10.0_f64, 0.8].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = ganser_drag_coefficient_u(re, sphericity).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ganser_drag_coefficient_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `ganser_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `ganser_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn ganser_drag_coefficient_u<T: Float>(
    re: Measured<T>,
    sphericity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::ganser_drag_coefficient_u(re, sphericity)
}

/// The Ganser drag coefficient with the full gradient and optional correlations.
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
/// use ricemath_fluid_particles::drag_shape::ganser_drag_coefficient_propagate;
/// let v = [10.0_f64, 0.8];
/// let p = ganser_drag_coefficient_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ganser_drag_coefficient_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `ganser_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `ganser_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn ganser_drag_coefficient_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    uncertain_part::ganser_drag_coefficient_propagate(values, std_dev, correlation)
}

/// The Holzer-Sommerfeld drag coefficient with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`holzer_sommerfeld_drag_coefficient`], each as one measured number. The value has the bits of the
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
/// use ricemath_fluid_particles::{drag_shape::holzer_sommerfeld_drag_coefficient_u, uncertain::Measured};
/// let [re, sphericity, crosswise_sphericity] = [10.0_f64, 0.8, 0.7].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = holzer_sommerfeld_drag_coefficient_u(re, sphericity, crosswise_sphericity).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`holzer_sommerfeld_drag_coefficient_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `holzer_sommerfeld_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `holzer_sommerfeld_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn holzer_sommerfeld_drag_coefficient_u<T: Float>(
    re: Measured<T>,
    sphericity: Measured<T>,
    crosswise_sphericity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::holzer_sommerfeld_drag_coefficient_u(re, sphericity, crosswise_sphericity)
}

/// The Holzer-Sommerfeld drag coefficient with the full gradient and optional correlations.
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
/// use ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient_propagate;
/// let v = [10.0_f64, 0.8, 0.7];
/// let p = holzer_sommerfeld_drag_coefficient_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`holzer_sommerfeld_drag_coefficient_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `holzer_sommerfeld_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `holzer_sommerfeld_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn holzer_sommerfeld_drag_coefficient_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    uncertain_part::holzer_sommerfeld_drag_coefficient_propagate(values, std_dev, correlation)
}

/// The Tran-Cong drag coefficient with measured inputs: value, `std_dev` and warning.
///
/// # Usage
///
/// Same arguments as [`tran_cong_drag_coefficient`], each as one measured number. The value has the bits of the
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
/// use ricemath_fluid_particles::{drag_shape::tran_cong_drag_coefficient_u, uncertain::Measured};
/// let [re, diameter_ratio, circularity] = [10.0_f64, 1.0, 0.8].map(|x| Measured::new(x, 0.001 * x).unwrap());
/// let r = tran_cong_drag_coefficient_u(re, diameter_ratio, circularity).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`tran_cong_drag_coefficient_propagate`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `tran_cong_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `tran_cong_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn tran_cong_drag_coefficient_u<T: Float>(
    re: Measured<T>,
    diameter_ratio: Measured<T>,
    circularity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    uncertain_part::tran_cong_drag_coefficient_u(re, diameter_ratio, circularity)
}

/// The Tran-Cong drag coefficient with the full gradient and optional correlations.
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
/// use ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient_propagate;
/// let v = [10.0_f64, 1.0, 0.8];
/// let p = tran_cong_drag_coefficient_propagate(v, v.map(|x| 0.001 * x), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`tran_cong_drag_coefficient_u`]
///
/// Precision: derivatives use f64, rounded once for f32 results.
///
/// # References
///
/// Same method as `tran_cong_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `tran_cong_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn tran_cong_drag_coefficient_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    uncertain_part::tran_cong_drag_coefficient_propagate(values, std_dev, correlation)
}
