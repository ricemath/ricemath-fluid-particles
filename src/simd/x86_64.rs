//! AVX2 division and addition in scalar operation order. Roots still use libm.

use crate::{
    Error, Float,
    batch::Law,
    error::{check_reynolds, value},
};
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd, _mm256_storeu_ps,
};

// Call only after run-time detection of AVX2. Float is sealed to f32 and f64.
pub(super) fn unary<T: Float>(re: &[T], out: &mut [Result<T, Error>], law: Law) {
    let narrow = T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS;
    let width = if narrow { 8 } else { 4 };
    let limit = match law {
        Law::Stokes => 1.0,
        Law::Oseen => 5.0,
        Law::Rouse => 200_000.0,
    };
    let mut inputs = re.chunks_exact(width);
    let mut outputs = out.chunks_exact_mut(width);
    for (input, output) in inputs.by_ref().zip(outputs.by_ref()) {
        let mut roots = [T::ONE; 8];
        if matches!(law, Law::Rouse) {
            for (root, &x) in roots.iter_mut().zip(input) {
                *root = x.sqrt();
            }
        }
        let mut values = [T::ZERO; 8];
        if narrow {
            // SAFETY: AVX2 was detected; sealed T is f32. Each buffer has at least 8 lanes.
            unsafe {
                lanes_f32(
                    input.as_ptr().cast(),
                    roots.as_ptr().cast(),
                    values.as_mut_ptr().cast(),
                    law,
                );
            }
        } else {
            // SAFETY: AVX2 was detected; sealed T is f64. Each buffer has at least 4 lanes.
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
        #[target_feature(enable = "avx2")]
        unsafe fn $name(input: *const $ty, roots: *const $ty, output: *mut $ty, law: Law) {
            // SAFETY: the caller supplies a readable full vector; unaligned loads are allowed.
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
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_div_ps,
    _mm256_add_ps
);
lanes!(
    lanes_f64,
    f64,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_div_pd,
    _mm256_add_pd
);
