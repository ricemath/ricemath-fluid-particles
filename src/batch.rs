//! Slice APIs for repeated sphere drag calculations, with scalar lane results.
//!
//! Equal lengths are required; length errors leave output unchanged.
//! Scalar results are independent. No allocation; chunks have at most 64 lanes.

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
            } => write!(
                f,
                "batch length mismatch: input {input_len}, output {output_len}"
            ),
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the active batch kernel.
///
/// # Usage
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
/// Uses [`crate::stokes_drag_coefficient`] for each dimensionless `re` (`0 < re <= 1`).
/// Precision: scalar result bits and errors are preserved. Equal lengths are required.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writing if lengths differ; scalar errors stay in each lane.
/// # Examples
/// ```
/// use ricemath_fluid_particles::stokes_drag_coefficient_batch;
/// let mut out = [Ok(0.0); 2];
/// stokes_drag_coefficient_batch(&[0.5_f64, 0.0], &mut out)?;
/// assert_eq!(out, [Ok(48.0), ricemath_fluid_particles::stokes_drag_coefficient(0.0)]);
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
/// Uses [`crate::oseen_drag_coefficient`] for each dimensionless `re` (`0 < re <= 5`).
/// Precision: scalar result bits and errors are preserved. Equal lengths are required.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writing if lengths differ; scalar errors stay in each lane.
/// # Examples
/// ```
/// let mut out = [Ok(0.0)];
/// ricemath_fluid_particles::oseen_drag_coefficient_batch(&[4.0_f32], &mut out)?;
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
/// Uses [`crate::rouse_drag_coefficient`] for each dimensionless `re` (`0 < re <= 200000`).
/// Precision: scalar result bits and errors are preserved. Equal lengths are required.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] without writing if lengths differ; scalar errors stay in each lane.
/// # Examples
/// ```
/// let mut out = [Ok(0.0)];
/// ricemath_fluid_particles::rouse_drag_coefficient_batch(&[1.0_f64], &mut out)?;
/// assert!(out[0].is_ok());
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
