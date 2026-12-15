//! Scalar lane kernel. The scalar functions define both operation order and errors.

use super::BatchError;
use crate::{Error, Float};

pub(super) fn unary<T: Float>(
    re: &[T],
    out: &mut [Result<T, Error>],
    scalar: fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    if re.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            input_len: re.len(),
            output_len: out.len(),
        });
    }
    for (inputs, outputs) in re.chunks(64).zip(out.chunks_mut(64)) {
        for (&input, output) in inputs.iter().zip(outputs) {
            *output = scalar(input);
        }
    }
    Ok(())
}
