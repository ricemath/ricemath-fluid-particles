//! The drag coefficient of a sphere at a small Reynolds number: the laws of Stokes and of
//! Oseen, and the correlation of Schiller and Naumann.
//!
//! Row: seed. Spec: `spec/drag_basic.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and
//! the `_f32` twin), functions `stokes_drag_coefficient`, `oseen_drag_coefficient` and
//! `schiller_naumann_drag_coefficient`.
//!
//! ```text
//! Stokes:            Cd = 24 / Re                          0 < Re <= 1     (STOKES_RE_MAX)
//! Oseen:             Cd = 24 / Re (1 + 3 Re / 16)
//!                       = 24 / Re + 4.5                    0 < Re <= 5     (OSEEN_RE_MAX)
//! Schiller-Naumann:  Cd = 24 / Re (1 + 0.15 Re^0.687)      0 < Re <= 1000  (SCHILLER_NAUMANN_RE_MAX)
//! ```
//!
//! `Re` is the particle Reynolds number (`numbers::particle_reynolds_number`). The drag force
//! on the sphere is `Cd (pi d^2 / 4) (rho_fluid v^2 / 2)`.
//!
//! Range rule (design point C4 of `PLAN.md`): each correlation has a stated range. An `Re`
//! above the upper end gives [`Error::OutOfRange`] `"re"`; the crate gives no extrapolated
//! value. The ranges are the choice of this crate (the sources were not read: `PROVENANCE.md`).
//! A coefficient is converted to the type with `T::from_f64`, so the `f32` functions use the
//! `f32` value of `0.687`; the fixture tolerances include this.

use crate::error::{Error, check_reynolds, value};
use crate::float::Float;

/// The upper end of the stated range of [`stokes_drag_coefficient`].
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const STOKES_RE_MAX: f64 = 1.0;
/// The upper end of the stated range of [`oseen_drag_coefficient`].
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const OSEEN_RE_MAX: f64 = 5.0;
/// The upper end of the stated range of [`schiller_naumann_drag_coefficient`].
/// Dimensionless `f64` value; converted to the caller type by numerical functions.
pub const SCHILLER_NAUMANN_RE_MAX: f64 = 1000.0;

/// Gives the drag on a sphere when the flow is very slow and smooth. Use it for tiny particles in a thick fluid.
///
/// The drag coefficient of a sphere in creeping flow (Stokes' law): `Cd = 24 / Re`.
///
/// # Usage
///
/// Use for creeping flow only. For `re` above 1 use a wider law such as Schiller-Naumann.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`STOKES_RE_MAX`] (1).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// In `f32`, `24 / re` overflows near `re = 1e-40`: use `f64` for a tiny `re`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`STOKES_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::stokes_drag_coefficient;
/// assert_eq!(stokes_drag_coefficient(0.5_f64), Ok(48.0));
/// assert!(stokes_drag_coefficient(2.0_f64).is_err());
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// For `Re` above 1, use [`crate::oseen_drag_coefficient`] (up to 5) or [`crate::schiller_naumann_drag_coefficient`] (up to 1000). [`crate::stokes_terminal_velocity`] is built on this law.
/// The method is described in the article [Stokes' law](https://en.wikipedia.org/wiki/Stokes%27_law).
///
/// # See also
///
/// - [`oseen_drag_coefficient`]: adds an inertia correction, up to `re = 5`.
/// - [`schiller_naumann_drag_coefficient`]: correlation up to `re = 1000`.
/// - [`stokes_terminal_velocity`](crate::stokes_terminal_velocity): settling speed in closed form under this law.
///
/// # References
///
/// Method: `docs/methods/drag_basic.md`, section `stokes_drag_coefficient`.
///
/// Gap: source not yet in the register; no source text was read.
pub fn stokes_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, STOKES_RE_MAX)?;
    value(T::from_f64(24.0) / re)
}

/// Gives the drag on a sphere for slow flow, a little more exact than the Stokes value.
///
/// The drag coefficient of a sphere with Oseen's first correction:
/// `Cd = 24 / Re (1 + 3 Re / 16)`, computed as `24 / Re + 4.5` (exact algebra, one rounding
/// less).
///
/// # Usage
///
/// Use for Oseen's first correction to Stokes' law. For `re` above 5 use Schiller-Naumann.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`OSEEN_RE_MAX`] (5).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// The range is a crate choice; the crate gives no extrapolated value.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`OSEEN_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::oseen_drag_coefficient;
/// assert_eq!(oseen_drag_coefficient(4.0_f64), Ok(10.5));
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// It is the next step after [`crate::stokes_drag_coefficient`]. For a larger `Re`, use [`crate::schiller_naumann_drag_coefficient`].
/// The method is described in the article [Oseen equations](https://en.wikipedia.org/wiki/Oseen_equations).
///
/// # See also
///
/// - [`stokes_drag_coefficient`]: no inertia term, never larger than this value.
/// - [`schiller_naumann_drag_coefficient`]: correlation up to `re = 1000`.
///
/// # References
///
/// Method: `docs/methods/drag_basic.md`, section `oseen_drag_coefficient`.
///
/// Gap: source not yet in the register; no source text was read.
pub fn oseen_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, OSEEN_RE_MAX)?;
    value(T::from_f64(24.0) / re + T::from_f64(4.5))
}

/// Gives the drag on a sphere for flow from slow up to fast but not yet chaotic. It is a good default for many sand and droplet jobs.
///
/// The drag coefficient of a sphere by the correlation of Schiller and Naumann:
/// `Cd = 24 / Re (1 + 0.15 Re^0.687)`.
///
/// Computed as `(24 / re) * (1 + 0.15 * re.powf(0.687))`.
///
/// # Usage
///
/// Use for a sphere up to moderate `re`. For a larger `re` use a fit such as Morrison.
/// Input: `re`, the particle Reynolds number (no unit), `0 < re <=` [`SCHILLER_NAUMANN_RE_MAX`] (1000).
/// Do not pass a diameter or velocity: compute `re` with [`particle_reynolds_number`](crate::particle_reynolds_number).
/// `f32` uses the `f32` value of the exponent `0.687`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"re"`: `re` is NaN, infinite, zero or negative.
/// - [`Error::OutOfRange`] `"re"`: `re` is above [`SCHILLER_NAUMANN_RE_MAX`].
/// - [`Error::NoValue`]: `24 / re` overflows at a tiny `re` (for example `1e-40` in `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_particles::schiller_naumann_drag_coefficient;
/// let cd = schiller_naumann_drag_coefficient(100.0_f64).unwrap();
/// assert!((cd - 1.091_731_1).abs() < 1e-6);
/// ```
///
/// Precision: arithmetic and converted coefficients/bounds use `T`; transcendentals use matching `libm`, without final-only f32 rounding.
///
/// # How it fits
///
/// It is the default pick when `Re` can be up to 1000. For slower flow, [`crate::stokes_drag_coefficient`] is simpler. For faster flow, use [`crate::clift_gauvin_drag_coefficient`] or [`crate::morrison_drag_coefficient`].
/// The method is described in the article [Curve fitting](https://en.wikipedia.org/wiki/Curve_fitting).
///
/// # See also
///
/// - [`stokes_drag_coefficient`]: creeping-flow limit, up to `re = 1`.
/// - [`clift_gauvin_drag_coefficient`](crate::clift_gauvin_drag_coefficient): whole-curve fit up to `re = 3e5`.
/// - [`drag_coefficient`](crate::drag_coefficient): the same value, with the law chosen at run time.
///
/// # References
///
/// Method: `docs/methods/drag_basic.md`, section `schiller_naumann_drag_coefficient`.
///
/// Gap: source not yet in the register; no source text was read.
pub fn schiller_naumann_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, SCHILLER_NAUMANN_RE_MAX)?;
    // D45: empirical evaluation in f64, one rounding to T at the result.
    let r = re.to_f64();
    value(T::from_f64(24.0 / r * (1.0 + 0.15 * libm::pow(r, 0.687))))
}

use crate::uncertain::{self, Measured, Propagated, Uncertain, UncertainError};

/// First-order uncertainty for [`stokes_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_basic::stokes_drag_coefficient_u, uncertain::Measured};
/// let result = stokes_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`stokes_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `stokes_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `stokes_drag_coefficient`; source not yet in the register; no source text was read.
pub fn stokes_drag_coefficient_u<T: Float>(
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = stokes_drag_coefficient(re.value())?;
    uncertain::measured_drag(value, re, "stokes", 0.0, STOKES_RE_MAX)
}

/// First-order uncertainty for [`stokes_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_basic::stokes_drag_coefficient_propagate, uncertain::Measured};
/// let result = stokes_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`stokes_drag_coefficient_u`]
///
/// # References
///
/// Same method as `stokes_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `stokes_drag_coefficient`; source not yet in the register; no source text was read.
pub fn stokes_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = stokes_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        0.0,
        T::from_f64(STOKES_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("stokes", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

/// First-order uncertainty for [`oseen_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_basic::oseen_drag_coefficient_u, uncertain::Measured};
/// let result = oseen_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`oseen_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `oseen_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `oseen_drag_coefficient`; source not yet in the register; no source text was read.
pub fn oseen_drag_coefficient_u<T: Float>(re: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let value = oseen_drag_coefficient(re.value())?;
    uncertain::measured_drag(value, re, "oseen", 0.0, OSEEN_RE_MAX)
}

/// First-order uncertainty for [`oseen_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_basic::oseen_drag_coefficient_propagate, uncertain::Measured};
/// let result = oseen_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`oseen_drag_coefficient_u`]
///
/// # References
///
/// Same method as `oseen_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `oseen_drag_coefficient`; source not yet in the register; no source text was read.
pub fn oseen_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = oseen_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        0.0,
        T::from_f64(OSEEN_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("oseen", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

/// First-order uncertainty for [`schiller_naumann_drag_coefficient`].
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_basic::schiller_naumann_drag_coefficient_u, uncertain::Measured};
/// let result = schiller_naumann_drag_coefficient_u(Measured::new(0.5_f64, 0.001).unwrap()).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
/// # See also
/// [`schiller_naumann_drag_coefficient_propagate`]
///
/// # References
///
/// Same method as `schiller_naumann_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `schiller_naumann_drag_coefficient`; source not yet in the register; no source text was read.
pub fn schiller_naumann_drag_coefficient_u<T: Float>(
    re: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = schiller_naumann_drag_coefficient(re.value())?;
    uncertain::measured_drag(value, re, "schiller_naumann", 0.0, SCHILLER_NAUMANN_RE_MAX)
}

/// First-order uncertainty for [`schiller_naumann_drag_coefficient`] with its full derivative.
///
/// # Usage
/// Same units and nominal range as the plain function. The value has identical bits.
/// A two-standard-deviation interval leaving the range warns about `re`.
/// Precision: derivative and uncertainty arithmetic use f64, rounded once for f32 results.
/// # Errors
/// Nominal errors are wrapped in `Plain`; invalid standard deviations or correlation
/// matrices are rejected. Nonfinite derivatives or uncertainties are unavailable.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{drag_basic::schiller_naumann_drag_coefficient_propagate, uncertain::Measured};
/// let result = schiller_naumann_drag_coefficient_propagate([0.5_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// # let _ = Measured::exact(1.0_f64);
/// ```
/// # See also
/// [`schiller_naumann_drag_coefficient_u`]
///
/// # References
///
/// Same method as `schiller_naumann_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `schiller_naumann_drag_coefficient`; source not yet in the register; no source text was read.
pub fn schiller_naumann_drag_coefficient_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [re] = values;
    let [sd] = std_dev;
    let value = schiller_naumann_drag_coefficient(re)?;
    let lower = uncertain::factor(correlation)?;
    let warning = uncertain::near(
        re.to_f64(),
        sd.to_f64(),
        0.0,
        T::from_f64(SCHILLER_NAUMANN_RE_MAX).to_f64(),
        "re",
    );
    uncertain::finish(
        value,
        std_dev,
        [uncertain::drag_gradient("schiller_naumann", re.to_f64())],
        lower,
        warning,
        ["re"],
    )
}

#[cfg(test)]
mod tests {
    use super::{
        OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX, oseen_drag_coefficient,
        schiller_naumann_drag_coefficient, stokes_drag_coefficient,
    };
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn small_re_limit_is_stokes() {
        for re in [1e-12_f64, 1e-9, 1e-6] {
            let s = stokes_drag_coefficient(re).unwrap();
            let o = oseen_drag_coefficient(re).unwrap();
            let n = schiller_naumann_drag_coefficient(re).unwrap();
            assert!(Float::abs(o / s - 1.0) <= re, "re={re}");
            assert!(
                Float::abs(n / s - 1.0) <= 0.2 * Float::powf(re, 0.687),
                "re={re}"
            );
        }
    }

    #[test]
    fn ends_of_the_ranges() {
        assert!(stokes_drag_coefficient(STOKES_RE_MAX).is_ok());
        assert!(oseen_drag_coefficient(<f32 as Float>::from_f64(OSEEN_RE_MAX)).is_ok());
        assert!(schiller_naumann_drag_coefficient(SCHILLER_NAUMANN_RE_MAX).is_ok());
        assert!(matches!(
            schiller_naumann_drag_coefficient(1000.5_f64),
            Err(Error::OutOfRange { name: "re", .. })
        ));
        assert!(matches!(
            oseen_drag_coefficient(5.5_f32),
            Err(Error::OutOfRange { name: "re", .. })
        ));
        assert!(matches!(
            stokes_drag_coefficient(-1.0_f64),
            Err(Error::InvalidInput { name: "re", .. })
        ));
        assert!(matches!(
            stokes_drag_coefficient(1e-40_f32),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn drag_falls_with_re() {
        let mut last = f64::MAX;
        for re in [1e-3_f64, 0.1, 1.0, 10.0, 100.0, 1000.0] {
            let cd = schiller_naumann_drag_coefficient(re).unwrap();
            assert!(cd < last, "re={re}");
            last = cd;
        }
    }
}
