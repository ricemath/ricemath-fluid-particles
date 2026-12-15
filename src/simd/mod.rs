//! Optional SIMD dispatch; the scalar kernels define every lane.

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "aarch64")]
mod aarch64;

pub(crate) fn active() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        option_env!("RICEMATH_FORCE_SCALAR").is_none() && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(target_arch = "aarch64")]
    {
        option_env!("RICEMATH_FORCE_SCALAR").is_none()
    }
    #[cfg(not(any(
        all(feature = "std", target_arch = "x86_64"),
        target_arch = "aarch64"
    )))]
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
    #[cfg(target_arch = "aarch64")]
    if active() {
        aarch64::unary(re, out, law);
        return true;
    }
    let _ = (re, out, law);
    false
}
