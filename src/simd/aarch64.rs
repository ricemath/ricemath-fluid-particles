//! NEON division and addition in scalar operation order. No fused multiply-add. Roots still use libm.

use crate::{
    Error, Float,
    batch::Law,
    error::{check_reynolds, value},
};
use core::arch::aarch64::{
    vaddq_f32, vaddq_f64, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64,
    vst1q_f32, vst1q_f64,
};

// NEON is always present on ARM64, so no run-time check is needed. Float is sealed to f32 and f64.
pub(super) fn unary<T: Float>(re: &[T], out: &mut [Result<T, Error>], law: Law) {
    let narrow = T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS;
    let width = if narrow { 4 } else { 2 };
    let limit = match law {
        Law::Stokes => 1.0,
        Law::Oseen => 5.0,
        Law::Rouse => 200_000.0,
    };
    let mut inputs = re.chunks_exact(width);
    let mut outputs = out.chunks_exact_mut(width);
    for (input, output) in inputs.by_ref().zip(outputs.by_ref()) {
        let mut roots = [T::ONE; 4];
        if matches!(law, Law::Rouse) {
            for (root, &x) in roots.iter_mut().zip(input) {
                *root = x.sqrt();
            }
        }
        let mut values = [T::ZERO; 4];
        if narrow {
            // SAFETY: sealed T is f32. Each buffer has at least 4 lanes.
            unsafe {
                lanes_f32(
                    input.as_ptr().cast(),
                    roots.as_ptr().cast(),
                    values.as_mut_ptr().cast(),
                    law,
                );
            }
        } else {
            // SAFETY: sealed T is f64. Each buffer has at least 2 lanes.
            unsafe {
                lanes_f64(
                    input.as_ptr().cast(),
                    roots.as_ptr().cast(),
                    values.as_mut_ptr().cast(),
                    law,
                );
            }
        }
        for ((&x, &y), dest) in input.iter().zip(&values).zip(output) {
            *dest = check_reynolds(x, limit).and_then(|()| value(y));
        }
    }
    for (&x, dest) in inputs.remainder().iter().zip(outputs.into_remainder()) {
        *dest = law.scalar(x);
    }
}

macro_rules! lanes {
    ($name:ident, $ty:ty, $load:ident, $store:ident, $set:ident, $div:ident, $add:ident) => {
        #[target_feature(enable = "neon")]
        unsafe fn $name(input: *const $ty, roots: *const $ty, output: *mut $ty, law: Law) {
            // SAFETY: the caller supplies a readable full vector.
            let re = unsafe { $load(input) };
            let base = $div($set(24.0), re);
            let result = match law {
                Law::Stokes => base,
                Law::Oseen => $add(base, $set(4.5)),
                Law::Rouse => {
                    // SAFETY: roots contains a readable full vector of matching libm roots.
                    let root = unsafe { $load(roots) };
                    $add($add(base, $div($set(3.0), root)), $set(0.34))
                }
            };
            // SAFETY: the caller supplies a writable full vector; it cannot alias input or roots.
            unsafe {
                $store(output, result);
            }
        }
    };
}

lanes!(
    lanes_f32,
    f32,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    vdivq_f32,
    vaddq_f32
);
lanes!(
    lanes_f64,
    f64,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    vdivq_f64,
    vaddq_f64
);
