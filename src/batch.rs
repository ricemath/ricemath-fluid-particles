//! Allocation-free slice APIs: independent scalar results in chunks of at most 64 lanes.

mod kernel;

use core::fmt;

use crate::{Error, Float};

/// A batch shape error, separate from the scalar error stored in each output lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The output length differs from the input length. No output was written.
    LengthMismatch {
        /// The number of input lanes.
        input_len: usize,
        /// The number of output lanes.
        output_len: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch {
            input_len,
            output_len,
        } = self;
        write!(
            f,
            "batch length mismatch: input {input_len}, output {output_len}"
        )
    }
}

impl core::error::Error for BatchError {}

/// Tells you which implementation the batch functions use.
///
/// The name of the active batch kernel.
/// # Usage
/// Identifies the active batch implementation.
/// Precision: every selected kernel preserves scalar result bits and errors.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_fluid_particles::batch_kernel()));
/// ```
///
/// # How it fits
///
/// It reports on [`crate::stokes_drag_coefficient_batch`], [`crate::oseen_drag_coefficient_batch`] and [`crate::rouse_drag_coefficient_batch`].
///
/// # See also
/// [`stokes_drag_coefficient_batch`].
///
/// # References
///
/// Method: `docs/methods/batch.md`, section `batch_kernel`.
///
/// The definition is written out in the method section.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::active() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

#[derive(Clone, Copy)]
pub(crate) enum Law {
    Stokes,
    Oseen,
    Rouse,
}

impl Law {
    pub(crate) fn scalar<T: Float>(self, re: T) -> Result<T, Error> {
        match self {
            Self::Stokes => crate::stokes_drag_coefficient(re),
            Self::Oseen => crate::oseen_drag_coefficient(re),
            Self::Rouse => crate::rouse_drag_coefficient(re),
        }
    }
}

/// Calculates Stokes drag for many Reynolds numbers in one call.
///
/// Stokes drag for a slice of particle Reynolds numbers.
///
/// # Usage
/// Uses [`crate::stokes_drag_coefficient`] for each dimensionless `re` (`0 < re <= 1`).
/// Precision: preserves scalar bits and errors; requires equal lengths.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writing if lengths differ; scalar errors stay in each lane.
/// # Examples
/// ```
/// let mut out = [Ok(0.0); 2];
/// ricemath_fluid_particles::stokes_drag_coefficient_batch(&[0.5_f64, 0.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(48.0), ricemath_fluid_particles::stokes_drag_coefficient(0.0)]);
/// ```
///
/// # How it fits
///
/// For one value, use [`crate::stokes_drag_coefficient`]. [`crate::batch_kernel`] tells which code runs.
///
/// # See also
/// [`crate::stokes_drag_coefficient`], [`batch_kernel`].
///
/// # References
///
/// Same method as `stokes_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `stokes_drag_coefficient`; source not yet in the register; no source text was read.
pub fn stokes_drag_coefficient_batch<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(re, out, Law::Stokes)
}

/// Calculates Oseen drag for many Reynolds numbers in one call.
///
/// Oseen drag for a slice of particle Reynolds numbers.
///
/// # Usage
/// Uses [`crate::oseen_drag_coefficient`] for each dimensionless `re` (`0 < re <= 5`).
/// Precision: preserves scalar bits and errors; requires equal lengths.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writing if lengths differ; scalar errors stay in each lane.
/// # Examples
/// ```
/// let mut out = [Ok(0.0)];
/// ricemath_fluid_particles::oseen_drag_coefficient_batch(&[4.0_f32], &mut out).unwrap();
/// assert_eq!(out, [Ok(10.5)]);
/// ```
///
/// # How it fits
///
/// For one value, use [`crate::oseen_drag_coefficient`]. [`crate::batch_kernel`] tells which code runs.
///
/// # See also
/// [`crate::oseen_drag_coefficient`], [`batch_kernel`].
///
/// # References
///
/// Same method as `oseen_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `oseen_drag_coefficient`; source not yet in the register; no source text was read.
pub fn oseen_drag_coefficient_batch<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(re, out, Law::Oseen)
}

/// Calculates Rouse drag for many Reynolds numbers in one call.
///
/// Rouse drag for a slice of particle Reynolds numbers.
///
/// # Usage
/// Uses [`crate::rouse_drag_coefficient`] for each dimensionless `re` (`0 < re <= 200000`).
/// Precision: preserves scalar bits and errors; requires equal lengths.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writing if lengths differ; scalar errors stay in each lane.
/// # Examples
/// ```
/// let mut out = [Ok(0.0)];
/// ricemath_fluid_particles::rouse_drag_coefficient_batch(&[1.0_f64], &mut out).unwrap();
/// assert_eq!(out, [ricemath_fluid_particles::rouse_drag_coefficient(1.0)]);
/// ```
///
/// # How it fits
///
/// For one value, use [`crate::rouse_drag_coefficient`]. [`crate::batch_kernel`] tells which code runs.
///
/// # See also
/// [`crate::rouse_drag_coefficient`], [`batch_kernel`].
///
/// # References
///
/// Same method as `rouse_drag_coefficient`; its sources are listed there.
///
/// Gap: same as `rouse_drag_coefficient`; the cited work was not read (read: none, locator missing).
pub fn rouse_drag_coefficient_batch<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(re, out, Law::Rouse)
}
