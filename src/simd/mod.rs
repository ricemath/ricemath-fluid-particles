//! Optional SIMD dispatch; the scalar kernels define every lane.

#[cfg(target_arch = "x86_64")]
mod x86_64;

pub(crate) fn active() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::env::var_os("RICEMATH_FORCE_SCALAR").is_none() && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    {
        false
    }
}

pub(crate) fn unary<T: crate::Float>(
    re: &[T],
    out: &mut [Result<T, crate::Error>],
    law: crate::batch::Law,
) -> bool {
    #[cfg(target_arch = "x86_64")]
    if active() {
        x86_64::unary(re, out, law);
        return true;
    }
    let _ = (re, out, law);
    false
}
