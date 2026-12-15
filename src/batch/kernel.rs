//! Scalar lane kernel. The scalar functions define both operation order and errors.

use super::BatchError;
use crate::{Error, Float};

pub(super) fn unary<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
    law: super::Law,
) -> Result<(), BatchError> {
    if re.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            input_len: re.len(),
            output_len: out.len(),
        });
    }
    #[cfg(feature = "simd")]
    if crate::simd::unary(re, out, law) {
        return Ok(());
    }
    for (inputs, outputs) in re.chunks(64).zip(out.chunks_mut(64)) {
        for (&input, output) in inputs.iter().zip(outputs) {
            *output = law.scalar(input);
        }
    }
    Ok(())
}
