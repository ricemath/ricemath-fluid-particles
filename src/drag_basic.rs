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
pub const STOKES_RE_MAX: f64 = 1.0;
/// The upper end of the stated range of [`oseen_drag_coefficient`].
pub const OSEEN_RE_MAX: f64 = 5.0;
/// The upper end of the stated range of [`schiller_naumann_drag_coefficient`].
pub const SCHILLER_NAUMANN_RE_MAX: f64 = 1000.0;

/// The drag coefficient of a sphere in creeping flow (Stokes' law): `Cd = 24 / Re`.
///
/// `re` is the particle Reynolds number: finite, greater than 0 and at most
/// [`STOKES_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for an `re` that is not finite or not greater than 0;
/// [`Error::OutOfRange`] `"re"` above [`STOKES_RE_MAX`]; [`Error::NoValue`] when `24 / re`
/// is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_basic::stokes_drag_coefficient;
/// assert_eq!(stokes_drag_coefficient(0.5_f64), Ok(48.0));
/// assert!(stokes_drag_coefficient(2.0_f64).is_err());
/// ```
pub fn stokes_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, STOKES_RE_MAX)?;
    value(T::from_f64(24.0) / re)
}

/// The drag coefficient of a sphere with Oseen's first correction:
/// `Cd = 24 / Re (1 + 3 Re / 16)`, computed as `24 / Re + 4.5` (exact algebra, one rounding
/// less).
///
/// `re` is finite, greater than 0 and at most [`OSEEN_RE_MAX`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for an `re` that is not finite or not greater than 0;
/// [`Error::OutOfRange`] `"re"` above [`OSEEN_RE_MAX`]; [`Error::NoValue`] when the result
/// is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_basic::oseen_drag_coefficient;
/// assert_eq!(oseen_drag_coefficient(4.0_f64), Ok(10.5));
/// ```
pub fn oseen_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, OSEEN_RE_MAX)?;
    value(T::from_f64(24.0) / re + T::from_f64(4.5))
}

/// The drag coefficient of a sphere by the correlation of Schiller and Naumann:
/// `Cd = 24 / Re (1 + 0.15 Re^0.687)`.
///
/// `re` is finite, greater than 0 and at most [`SCHILLER_NAUMANN_RE_MAX`]. Computed as
/// `(24 / re) * (1 + 0.15 * re.powf(0.687))`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"re"` for an `re` that is not finite or not greater than 0;
/// [`Error::OutOfRange`] `"re"` above [`SCHILLER_NAUMANN_RE_MAX`]; [`Error::NoValue`] when
/// the result is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient;
/// // Re = 100: 0.24 (1 + 0.15 * 100^0.687) = 1.0917...
/// let cd = schiller_naumann_drag_coefficient(100.0_f64).unwrap();
/// assert!((cd - 1.091_731_1).abs() < 1e-6);
/// ```
pub fn schiller_naumann_drag_coefficient<T: Float>(re: T) -> Result<T, Error> {
    check_reynolds(re, SCHILLER_NAUMANN_RE_MAX)?;
    let stokes = T::from_f64(24.0) / re;
    value(stokes * (T::ONE + T::from_f64(0.15) * re.powf(T::from_f64(0.687))))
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
