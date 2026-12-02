//! A thin C layer over the Rust crate, with no formulas of its own.
//! Status zero means success; errors encode a kind and an optional argument position.
//! A non-null output is written once on success and remains unchanged on failure.
//! Calls keep no state and are safe across threads with independent output storage.
//! Returned strings are static, NUL-terminated, and must not be freed or modified.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_fluid_particles::{DragLaw, Error, Float};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_FLUIDPARTICLES_OK: i32 = 0;
/// An input is invalid (`Error::InvalidInput`).
pub const RM_FLUIDPARTICLES_INVALID_INPUT: i32 = 1;
/// An input exceeds the correlation range (`Error::OutOfRange`).
pub const RM_FLUIDPARTICLES_OUT_OF_RANGE: i32 = 2;
/// No finite result exists (`Error::NoValue`).
pub const RM_FLUIDPARTICLES_NO_VALUE: i32 = 3;
/// The solver did not converge (`Error::NoConvergence`).
pub const RM_FLUIDPARTICLES_NO_CONVERGENCE: i32 = 4;
/// An output pointer is null.
pub const RM_FLUIDPARTICLES_NULL_POINTER: i32 = 5;
/// A Rust panic was caught.
pub const RM_FLUIDPARTICLES_PANIC: i32 = 6;
/// An error variant unknown to this version.
pub const RM_FLUIDPARTICLES_UNKNOWN_ERROR: i32 = 7;
/// Code for the STOKES drag law.
pub const RM_FLUIDPARTICLES_LAW_STOKES: i32 = 0;
/// Code for the OSEEN drag law.
pub const RM_FLUIDPARTICLES_LAW_OSEEN: i32 = 1;
/// Code for the SCHILLER-NAUMANN drag law.
pub const RM_FLUIDPARTICLES_LAW_SCHILLER_NAUMANN: i32 = 2;
/// Code for the CLIFT-GAUVIN drag law.
pub const RM_FLUIDPARTICLES_LAW_CLIFT_GAUVIN: i32 = 3;
/// Code for the HAIDER-LEVENSPIEL drag law.
pub const RM_FLUIDPARTICLES_LAW_HAIDER_LEVENSPIEL: i32 = 4;
/// Code for the MORRISON drag law.
pub const RM_FLUIDPARTICLES_LAW_MORRISON: i32 = 5;
/// Code for the CHENG drag law.
pub const RM_FLUIDPARTICLES_LAW_CHENG: i32 = 6;
/// Code for the KHAN-RICHARDSON drag law.
pub const RM_FLUIDPARTICLES_LAW_KHAN_RICHARDSON: i32 = 7;
/// Code for the SWAMEE-OJHA drag law.
pub const RM_FLUIDPARTICLES_LAW_SWAMEE_OJHA: i32 = 8;
/// Code for the ROUSE drag law.
pub const RM_FLUIDPARTICLES_LAW_ROUSE: i32 = 9;
/// Code for the HAIDER-LEVENSPIEL-SHAPE drag law.
pub const RM_FLUIDPARTICLES_LAW_HAIDER_LEVENSPIEL_SHAPE: i32 = 10;
/// Code for the GANSER drag law.
pub const RM_FLUIDPARTICLES_LAW_GANSER: i32 = 11;

fn position_code(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .and_then(|offset| offset.checked_add(kind))
        .unwrap_or(kind)
}

/// Encodes an error kind and the position of its named argument in `inputs`.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_FLUIDPARTICLES_INVALID_INPUT, Some(name)),
        Error::OutOfRange { name, .. } => (RM_FLUIDPARTICLES_OUT_OF_RANGE, Some(name)),
        Error::NoValue { .. } => (RM_FLUIDPARTICLES_NO_VALUE, None),
        Error::NoConvergence { .. } => (RM_FLUIDPARTICLES_NO_CONVERGENCE, None),
        _ => (RM_FLUIDPARTICLES_UNKNOWN_ERROR, None),
    };
    position_code(
        kind,
        name.and_then(|name| inputs.iter().position(|input| input == name)),
    )
}

/// Selects a drag law without validating its shape inputs.
///
/// # Errors
/// Returns `InvalidInput` named `law` for codes outside 0 through 11.
pub fn law_of<T: Float>(law: i32, sphericity: T) -> Result<DragLaw<T>, Error> {
    Ok(match law {
        0 => DragLaw::Stokes,
        1 => DragLaw::Oseen,
        2 => DragLaw::SchillerNaumann,
        3 => DragLaw::CliftGauvin,
        4 => DragLaw::HaiderLevenspiel,
        5 => DragLaw::Morrison,
        6 => DragLaw::Cheng,
        7 => DragLaw::KhanRichardson,
        8 => DragLaw::SwameeOjha,
        9 => DragLaw::Rouse,
        10 => DragLaw::HaiderLevenspielShape { sphericity },
        11 => DragLaw::Ganser { sphericity },
        _ => {
            return Err(Error::InvalidInput {
                name: "law",
                reason: "must be a drag law code from 0 to 11",
            });
        }
    })
}

/// Extracts the error kind from a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidparticles_error_kind(code: i32) -> i32 {
    code & 255
}

/// Returns the static name of a status code's error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidparticles_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"out_of_range",
        3 => c"no_value",
        4 => c"no_convergence",
        5 => c"null_pointer",
        6 => c"panic",
        7 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// Returns the static NUL-terminated version of the core crate.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidparticles_version() -> *const c_char {
    static VERSION: [u8; ricemath_fluid_particles::VERSION.len() + 1] = const {
        let mut source = ricemath_fluid_particles::VERSION.as_bytes();
        let mut bytes = [0; ricemath_fluid_particles::VERSION.len() + 1];
        let mut target: &mut [u8] = &mut bytes;
        while let ([byte, rest @ ..], [slot, tail @ ..]) = (source, target) {
            *slot = *byte;
            source = rest;
            target = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

unsafe fn scalar_result<T>(
    out: *mut T,
    inputs: &[&str],
    call: impl FnOnce() -> Result<T, Error>,
) -> i32 {
    if out.is_null() {
        return position_code(RM_FLUIDPARTICLES_NULL_POINTER, inputs.len().checked_sub(1));
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) else {
        return RM_FLUIDPARTICLES_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = call();
    match result {
        Ok(value) => {
            // SAFETY: the caller guarantees aligned, writable, exclusive output storage.
            unsafe {
                out.write(value);
            }
            RM_FLUIDPARTICLES_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}

macro_rules! scalar {
    ($doc:literal, $c64:ident, $c32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $doc, $c64, f64, $core, $($arg),+);
        scalar!(@one $doc, $c32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// A non-null `out` must point to aligned, writable storage of the result type,
        /// exclusively accessible for this call. Null is accepted as an error.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)+ out: *mut $ty) -> i32 {
            // SAFETY: the exported function's caller guarantees valid output storage.
            unsafe { scalar_result(out, &[$(stringify!($arg),)+ "out"], || $core($($arg),+)) }
        }
    };
}

#[rustfmt::skip]
scalar!("Computes the dimensionless particle Reynolds number.", rm_fluidparticles_particle_reynolds_number, rm_fluidparticles_particle_reynolds_number_f32, ricemath_fluid_particles::numbers::particle_reynolds_number, velocity, diameter, rho_fluid, mu);
#[rustfmt::skip]
scalar!("Computes the dimensionless packed bed Reynolds number.", rm_fluidparticles_packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number_f32, ricemath_fluid_particles::numbers::packed_bed_reynolds_number, velocity, diameter, rho_fluid, mu, voidage);
#[rustfmt::skip]
scalar!("Computes the dimensionless Archimedes number.", rm_fluidparticles_archimedes_number, rm_fluidparticles_archimedes_number_f32, ricemath_fluid_particles::numbers::archimedes_number, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
scalar!("Computes the dimensionless Stokes drag coefficient.", rm_fluidparticles_stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient_f32, ricemath_fluid_particles::drag_basic::stokes_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Oseen drag coefficient.", rm_fluidparticles_oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient_f32, ricemath_fluid_particles::drag_basic::oseen_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Schiller-Naumann drag coefficient.", rm_fluidparticles_schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient_f32, ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Clift-Gauvin drag coefficient.", rm_fluidparticles_clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::clift_gauvin_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Haider-Levenspiel drag coefficient.", rm_fluidparticles_haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::haider_levenspiel_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Morrison drag coefficient.", rm_fluidparticles_morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::morrison_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Cheng drag coefficient.", rm_fluidparticles_cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::cheng_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Khan-Richardson drag coefficient.", rm_fluidparticles_khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Swamee-Ojha drag coefficient.", rm_fluidparticles_swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Rouse drag coefficient.", rm_fluidparticles_rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::rouse_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Haider-Levenspiel shape drag coefficient.", rm_fluidparticles_haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient, re, sphericity);
#[rustfmt::skip]
scalar!("Computes the dimensionless Ganser drag coefficient.", rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::ganser_drag_coefficient, re, sphericity);

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! check_parity {
        ($test:ident, $ty:ty, $call:ident, $module:ident, $name:ident, ($($arg:expr),+)) => {
            #[test]
            fn $test() {
                let mut out: $ty = -17.0;
                let expected = ricemath_fluid_particles::$module::$name::<$ty>($($arg),+);
                // SAFETY: out is an aligned, live, exclusively borrowed scalar.
                let status = unsafe { $call($($arg),+, &raw mut out) };
                match expected {
                    Ok(value) => {
                        assert_eq!(status, 0);
                        assert_eq!(out.to_bits(), value.to_bits());
                    }
                    Err(e) => {
                        assert_eq!(status, error_code(&e, &[]));
                        assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                    }
                }
            }
        };
    }
    macro_rules! parity {
        ($name:ident, $c64:ident, $c32:ident, $module:ident, ($($arg:expr),+)) => {
            mod $name {
                use super::*;
                check_parity!(double, f64, $c64, $module, $name, ($($arg),+));
                check_parity!(single, f32, $c32, $module, $name, ($($arg),+));
            }
        };
    }
    parity!(particle_reynolds_number, rm_fluidparticles_particle_reynolds_number, rm_fluidparticles_particle_reynolds_number_f32, numbers, (-0.5, 0.0001, 1000.0, 0.001));
    parity!(packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number_f32, numbers, (-0.5, 0.0001, 1000.0, 0.001, 0.4));
    parity!(archimedes_number, rm_fluidparticles_archimedes_number, rm_fluidparticles_archimedes_number_f32, numbers, (1e-06, 2650.0, 1000.0, 0.001, 9.80665));
    parity!(stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient_f32, drag_basic, (1e-38));
    parity!(oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient_f32, drag_basic, (1e-38));
    parity!(schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient_f32, drag_basic, (1e-38));
    parity!(clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient_f32, drag_curve, (1e-38));
    parity!(haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32, drag_curve, (1e-38));
    parity!(morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient_f32, drag_curve, (1e-38));
    parity!(cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient_f32, drag_simple, (1e-38));
    parity!(khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient_f32, drag_simple, (1e-38));
    parity!(swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient_f32, drag_simple, (1e-38));
    parity!(rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient_f32, drag_simple, (1e-38));
    parity!(haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32, drag_shape, (1e-06, 1.0));
    parity!(ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient_f32, drag_shape, (1e-06, 1.0));
    check_parity!(particle_reynolds_number_valid_f32, f32, rm_fluidparticles_particle_reynolds_number_f32, numbers, particle_reynolds_number, (-0.5, 0.0001, 1000.0, 0.001));
    check_parity!(packed_bed_reynolds_number_valid_f32, f32, rm_fluidparticles_packed_bed_reynolds_number_f32, numbers, packed_bed_reynolds_number, (-0.5, 0.0001, 1000.0, 0.001, 0.4));
    check_parity!(archimedes_number_valid_f32, f32, rm_fluidparticles_archimedes_number_f32, numbers, archimedes_number, (1e-06, 2650.0, 1000.0, 0.001, 9.80665));
    check_parity!(stokes_drag_coefficient_valid_f32, f32, rm_fluidparticles_stokes_drag_coefficient_f32, drag_basic, stokes_drag_coefficient, (1e-30));
    check_parity!(oseen_drag_coefficient_valid_f32, f32, rm_fluidparticles_oseen_drag_coefficient_f32, drag_basic, oseen_drag_coefficient, (1e-30));
    check_parity!(schiller_naumann_drag_coefficient_valid_f32, f32, rm_fluidparticles_schiller_naumann_drag_coefficient_f32, drag_basic, schiller_naumann_drag_coefficient, (1e-30));
    check_parity!(clift_gauvin_drag_coefficient_valid_f32, f32, rm_fluidparticles_clift_gauvin_drag_coefficient_f32, drag_curve, clift_gauvin_drag_coefficient, (1e-30));
    check_parity!(haider_levenspiel_drag_coefficient_valid_f32, f32, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32, drag_curve, haider_levenspiel_drag_coefficient, (1e-30));
    check_parity!(morrison_drag_coefficient_valid_f32, f32, rm_fluidparticles_morrison_drag_coefficient_f32, drag_curve, morrison_drag_coefficient, (1e-30));
    check_parity!(cheng_drag_coefficient_valid_f32, f32, rm_fluidparticles_cheng_drag_coefficient_f32, drag_simple, cheng_drag_coefficient, (1e-30));
    check_parity!(khan_richardson_drag_coefficient_valid_f32, f32, rm_fluidparticles_khan_richardson_drag_coefficient_f32, drag_simple, khan_richardson_drag_coefficient, (1e-30));
    check_parity!(swamee_ojha_drag_coefficient_valid_f32, f32, rm_fluidparticles_swamee_ojha_drag_coefficient_f32, drag_simple, swamee_ojha_drag_coefficient, (1e-30));
    check_parity!(rouse_drag_coefficient_valid_f32, f32, rm_fluidparticles_rouse_drag_coefficient_f32, drag_simple, rouse_drag_coefficient, (1e-30));
    check_parity!(haider_levenspiel_shape_drag_coefficient_valid_f32, f32, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32, drag_shape, haider_levenspiel_shape_drag_coefficient, (1e-06, 1.0));
    check_parity!(ganser_drag_coefficient_valid_f32, f32, rm_fluidparticles_ganser_drag_coefficient_f32, drag_shape, ganser_drag_coefficient, (1e-06, 1.0));

    macro_rules! statuses {
        ($test:ident, $ty:ty, $stokes:ident, $ganser:ident, $ar:ident) => {
            #[test]
            fn $test() {
                let mut out: $ty = -17.0;
                // SAFETY: out is live, aligned, writable, and exclusive for this call.
                assert_eq!(unsafe { $stokes(0.5, &raw mut out) }, 0);
                assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                for (re, code) in [(2.0, 258), (0.0, 257), (<$ty>::NAN, 257)] {
                    // SAFETY: out is live, aligned, writable, and exclusive for this call.
                    assert_eq!(unsafe { $stokes(re, &raw mut out) }, code);
                    assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                }
                for (shape, code) in [(1.5, 513), (0.05, 514)] {
                    // SAFETY: out is live, aligned, writable, and exclusive for this call.
                    assert_eq!(unsafe { $ganser(1.0, shape, &raw mut out) }, code);
                    assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                }
                // SAFETY: out is live, aligned, writable, and exclusive for this call.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.0, 9.8, &raw mut out) }, 1025);
                assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                // SAFETY: null is explicitly accepted and rejected before any write.
                assert_eq!(unsafe { $stokes(0.5, core::ptr::null_mut()) }, 517);
                // SAFETY: null is explicitly accepted and rejected before any write.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.001, 9.8, core::ptr::null_mut()) }, 1541);
            }
        };
    }
    statuses!(statuses_f64, f64, rm_fluidparticles_stokes_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_archimedes_number);
    statuses!(statuses_f32, f32, rm_fluidparticles_stokes_drag_coefficient_f32, rm_fluidparticles_ganser_drag_coefficient_f32, rm_fluidparticles_archimedes_number_f32);

    #[test]
    fn helpers_and_strings() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["re"]), 3);
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 4);
        assert_eq!(error_code(&Error::InvalidInput { name: "zz", reason: "r" }, &["re"]), 1);
        assert!(matches!(law_of(12, 0.7), Err(Error::InvalidInput { name: "law", .. })));
        assert_eq!(law_of(10, 0.7_f64), Ok(DragLaw::HaiderLevenspielShape { sphericity: 0.7 }));
        assert_eq!(rm_fluidparticles_error_kind(1025), 1);
        for (code, name) in (0..=7).zip([c"ok", c"invalid_input", c"out_of_range", c"no_value", c"no_convergence", c"null_pointer", c"panic", c"unknown_error"]).chain([(99, c"unknown"), (258, c"out_of_range")]) {
            // SAFETY: the export returns a static, NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_fluidparticles_error_kind_name(code)) }, name);
        }
        // SAFETY: the export returns a static, NUL-terminated version string.
        assert_eq!(unsafe { CStr::from_ptr(rm_fluidparticles_version()) }.to_bytes(), ricemath_fluid_particles::VERSION.as_bytes());
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_preserves_output() {
        let mut out = 19.0_f64;
        // SAFETY: out is aligned, writable, and exclusive throughout the call.
        let code = unsafe { scalar_result(&raw mut out, &["out"], || panic!("test panic")) };
        assert_eq!(code, RM_FLUIDPARTICLES_PANIC);
        assert_eq!(out.to_bits(), 19.0_f64.to_bits());
    }
    // Given the C detail type, when laid out, then every ABI offset is fixed.
    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmFluidparticlesErrorDetail>(), 208);
        assert_eq!([
            offset_of!(RmFluidparticlesErrorDetail, code), offset_of!(RmFluidparticlesErrorDetail, set),
            offset_of!(RmFluidparticlesErrorDetail, expected), offset_of!(RmFluidparticlesErrorDetail, found),
            offset_of!(RmFluidparticlesErrorDetail, index), offset_of!(RmFluidparticlesErrorDetail, expected_value),
            offset_of!(RmFluidparticlesErrorDetail, found_value), offset_of!(RmFluidparticlesErrorDetail, field),
            offset_of!(RmFluidparticlesErrorDetail, reason),
        ], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_FLUIDPARTICLES_DETAIL_EXPECTED, RM_FLUIDPARTICLES_DETAIL_FOUND,
            RM_FLUIDPARTICLES_DETAIL_INDEX, RM_FLUIDPARTICLES_DETAIL_EXPECTED_VALUE,
            RM_FLUIDPARTICLES_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }

    fn dirty_detail() -> RmFluidparticlesErrorDetail {
        RmFluidparticlesErrorDetail { code: -1, set: 31, expected: 1, found: 2, index: 3,
            expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] }
    }

    fn check_text(bytes: &[c_char], text: &str) {
        assert!(bytes.iter().take(text.len()).copied().map(|b| u8::from_ne_bytes(b.to_ne_bytes())).eq(text.bytes()));
        assert!(bytes.iter().skip(text.len()).all(|b| *b == 0));
        assert!(text.len() < bytes.len());
    }

    fn check_detail(detail: &RmFluidparticlesErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(detail.code, code);
        assert_eq!((detail.set, detail.expected, detail.found, detail.index), (0, 0, 0, 0));
        assert_eq!((detail.expected_value.to_bits(), detail.found_value.to_bits()), (0, 0));
        check_text(&detail.field, field);
        check_text(&detail.reason, reason);
    }

    macro_rules! error_details {
        ($test:ident, $ty:ty, $stokes:ident, $ganser:ident, $ar:ident) => {
            // Given dirty details, when calls fail or succeed, then codes, outputs and details agree.
            #[test]
            fn $test() {
                let mut out: $ty = -17.0;
                let mut detail = dirty_detail();
                for (re, code, reason) in [(2.0, 258, "above the upper end of the stated range of the correlation"),
                    (0.0, 257, "must be greater than 0")] {
                    detail = dirty_detail();
                    // SAFETY: both pointers refer to separate, aligned, exclusive live storage.
                    assert_eq!(unsafe { $stokes(re, &raw mut out, &raw mut detail) }, code);
                    check_detail(&detail, code, "re", reason);
                    // SAFETY: out is valid and a null detail is accepted.
                    assert_eq!(unsafe { $stokes(re, &raw mut out, core::ptr::null_mut()) }, code);
                    assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                }
                // SAFETY: both pointers refer to separate, aligned, exclusive live storage.
                assert_eq!(unsafe { $stokes(0.5, &raw mut out, &raw mut detail) }, 0);
                check_detail(&detail, 0, "", "");
                assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                out = -17.0;
                detail = dirty_detail();
                // SAFETY: both pointers refer to separate, aligned, exclusive live storage.
                assert_eq!(unsafe { $ganser(1.0, 1.5, &raw mut out, &raw mut detail) }, 513);
                check_detail(&detail, 513, "sphericity", "must be finite, greater than 0 and at most 1");
                // SAFETY: out is valid and a null detail is accepted.
                assert_eq!(unsafe { $ganser(1.0, 1.5, &raw mut out, core::ptr::null_mut()) }, 513);
                detail = dirty_detail();
                // SAFETY: both pointers refer to separate, aligned, exclusive live storage.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.0, 9.8, &raw mut out, &raw mut detail) }, 1025);
                check_detail(&detail, 1025, "mu", "must be greater than 0");
                // SAFETY: out is valid and a null detail is accepted.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.0, 9.8, &raw mut out, core::ptr::null_mut()) }, 1025);
                detail = dirty_detail();
                // SAFETY: detail is writable and null out is accepted as an error.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.0, 9.8, core::ptr::null_mut(), &raw mut detail) }, 1541);
                check_detail(&detail, 1541, "out", "the pointer is null");
                // SAFETY: null pointers are accepted and checked before writing.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.0, 9.8, core::ptr::null_mut(), core::ptr::null_mut()) }, 1541);
                assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
            }
        };
    }
    error_details!(details_f64, f64, rm_fluidparticles_stokes_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_archimedes_number);
    error_details!(details_f32, f32, rm_fluidparticles_stokes_drag_coefficient_f32, rm_fluidparticles_ganser_drag_coefficient_f32, rm_fluidparticles_archimedes_number_f32);

    // Given core-only names or nameless faults, when converted, then their text survives.
    #[test]
    fn core_fault_details() {
        let reason = "the terminal Reynolds number is above the range of the drag law";
        let fault = fault_of(&Error::OutOfRange { name: "ar", reason },
            &["law", "sphericity", "diameter", "rho_particle", "rho_fluid", "mu", "g", "out"]);
        check_detail(&fault.detail(), 2, "ar", reason);
        let reason = "the result is not a finite value of the type";
        check_detail(&fault_of(&Error::NoValue { reason }, &["re", "out"]).detail(), 3, "", reason);
        check_detail(&fault_of(&Error::NoConvergence { reason }, &[]).detail(), 4, "", reason);
    }

    // Given boundary-length UTF-8, when copied, then whole characters and zero tails remain.
    #[test]
    fn detail_text_boundaries() {
        for (text, expected) in [
            ("1234567890123456789012345678901", "1234567890123456789012345678901"),
            ("12345678901234567890123456789012", "1234567890123456789012345678901"),
            ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"),
            ("123456789012345678901234567890é", "123456789012345678901234567890"),
        ] {
            let detail = Fault { code: 1, field: text, reason: text }.detail();
            check_detail(&detail, 1, expected, text);
            let mut bytes = [0_u8; 32];
            for (slot, byte) in bytes.iter_mut().zip(detail.field) { *slot = u8::from_ne_bytes(byte.to_ne_bytes()); }
            assert!(core::str::from_utf8(&bytes).is_ok());
        }
        let text = "é".repeat(64);
        let mut bytes = [0; 128];
        copy_text(&mut bytes, &text);
        check_text(&bytes, &"é".repeat(63));
    }

    #[cfg(feature = "std")]
    #[test]
    fn concurrent_details() {
        std::thread::scope(|scope| {
            for which in 0..4 {
                scope.spawn(move || {
                    details_f64();
                    details_f32();
                    let mut out = -17.0;
                    let mut detail = dirty_detail();
                    let (code, field) = match which {
                        0 => {
                            // SAFETY: out and detail are separate, aligned, exclusive storage.
                            (unsafe { rm_fluidparticles_stokes_drag_coefficient(2.0, &raw mut out, &raw mut detail) }, "re")
                        }
                        1 => {
                            // SAFETY: out and detail are separate, aligned, exclusive storage.
                            (unsafe { rm_fluidparticles_ganser_drag_coefficient(1.0, 1.5, &raw mut out, &raw mut detail) }, "sphericity")
                        }
                        2 => {
                            // SAFETY: out and detail are separate, aligned, exclusive storage.
                            (unsafe { rm_fluidparticles_archimedes_number(1.0, 2.0, 1.0, 0.0, 9.8, &raw mut out, &raw mut detail) }, "mu")
                        }
                        _ => {
                            // SAFETY: detail is writable and null out is accepted as an error.
                            (unsafe { rm_fluidparticles_archimedes_number(1.0, 2.0, 1.0, 1.0, 9.8, core::ptr::null_mut(), &raw mut detail) }, "out")
                        }
                    };
                    assert_eq!(detail.code, code);
                    check_text(&detail.field, field);
                });
            }
        });
    }

}
