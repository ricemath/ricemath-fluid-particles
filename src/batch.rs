//! Slice APIs for repeated sphere drag calculations, with scalar lane results.
//!
//! Inputs and output must have equal lengths. A length error leaves output unchanged.
//! Each output is the complete scalar result, so an invalid lane does not stop its neighbours.
//! No allocation is needed; kernels process chunks of at most 64 lanes.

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
        match self {
            Self::LengthMismatch {
                input_len,
                output_len,
            } => {
                write!(
                    f,
                    "batch length mismatch: input {input_len}, output {output_len}"
                )
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the active batch kernel.
///
/// # Usage
/// Query to identify the implementation used by the batch API.
/// # Examples
/// ```
/// assert_eq!(ricemath_fluid_particles::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`stokes_drag_coefficient_batch`].
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Stokes drag for a slice of particle Reynolds numbers.
///
/// # Usage
/// Pass dimensionless `re` and an equally long output slice. Each lane uses
/// [`crate::stokes_drag_coefficient`], including its range `0 < re <= 1`.
/// Precision: values have the same bits as the scalar result in the caller type.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before any write if lengths differ.
/// Each output lane holds its scalar [`Error`], without stopping other lanes.
/// # Examples
/// ```
/// use ricemath_fluid_particles::stokes_drag_coefficient_batch;
/// let mut out = [Ok(0.0); 2];
/// stokes_drag_coefficient_batch(&[0.5_f64, 0.0], &mut out)?;
/// assert_eq!(out[0], Ok(48.0));
/// assert!(out[1].is_err());
/// # Ok::<(), ricemath_fluid_particles::BatchError>(())
/// ```
/// # See also
/// [`crate::stokes_drag_coefficient`], [`batch_kernel`].
pub fn stokes_drag_coefficient_batch<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(re, out, crate::stokes_drag_coefficient)
}

/// Oseen drag for a slice of particle Reynolds numbers.
///
/// # Usage
/// Pass dimensionless `re` and an equally long output slice. Each lane uses
/// [`crate::oseen_drag_coefficient`], including its range `0 < re <= 5`.
/// Precision: values have the same bits as the scalar result in the caller type.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before any write if lengths differ.
/// Each output lane holds its scalar [`Error`], without stopping other lanes.
/// # Examples
/// ```
/// use ricemath_fluid_particles::oseen_drag_coefficient_batch;
/// let mut out = [Ok(0.0)];
/// oseen_drag_coefficient_batch(&[4.0_f32], &mut out)?;
/// assert_eq!(out, [Ok(10.5)]);
/// # Ok::<(), ricemath_fluid_particles::BatchError>(())
/// ```
/// # See also
/// [`crate::oseen_drag_coefficient`], [`batch_kernel`].
pub fn oseen_drag_coefficient_batch<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(re, out, crate::oseen_drag_coefficient)
}

/// Rouse drag for a slice of particle Reynolds numbers.
///
/// # Usage
/// Pass dimensionless `re` and an equally long output slice. Each lane uses
/// [`crate::rouse_drag_coefficient`], including its range `0 < re <= 200000`.
/// Precision: values have the same bits as the scalar result in the caller type.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before any write if lengths differ.
/// Each output lane holds its scalar [`Error`], without stopping other lanes.
/// # Examples
/// ```
/// use ricemath_fluid_particles::{rouse_drag_coefficient, rouse_drag_coefficient_batch};
/// let mut out = [Ok(0.0)];
/// rouse_drag_coefficient_batch(&[1.0_f64], &mut out)?;
/// assert_eq!(out, [rouse_drag_coefficient(1.0)]);
/// # Ok::<(), ricemath_fluid_particles::BatchError>(())
/// ```
/// # See also
/// [`crate::rouse_drag_coefficient`], [`batch_kernel`].
pub fn rouse_drag_coefficient_batch<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::unary(re, out, crate::rouse_drag_coefficient)
}
