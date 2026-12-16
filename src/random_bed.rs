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
pub fn random_bed_voidage_dixon<T: Float>(diameter_ratio: T) -> Result<T, Error> {
    check_ratio(diameter_ratio)?;
    let linear = T::from_f64(0.05) + T::from_f64(0.412) * diameter_ratio;
    Ok(T::from_f64(0.4) + linear * diameter_ratio)
}
