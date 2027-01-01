//! A thin C layer over the Rust crate, with no formulas of its own.
//! Status zero means success; errors encode a kind and an optional argument position.
//! A non-null output is written once on success and remains unchanged on failure.
//! Calls keep no state and are safe across threads with independent output storage.
//! Returned strings are static, NUL-terminated, and must not be freed or modified.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{c_char, c_void};
use ricemath_fluid_particles::{DragLaw, Error, Float};

#[rustfmt::skip]
pub mod forms;
pub use forms::*;
pub mod uncertain;

/// An exact ratio `num / den` for the `_ratio` and `_i64` forms of the C library.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// The numerator.
    pub num: i64,
    /// The denominator; 0 is an error for an input.
    pub den: i64,
}

/// The pair that the core crate takes for a ratio input.
pub(crate) const fn pair(x: RmRatio) -> (i64, i64) {
    (x.num, x.den)
}

/// Converts an exact result; a result that does not fit in 64 bits is an error.
pub(crate) fn ratio_out(x: ricemath_fluid_particles::Fraction) -> Result<RmRatio, Error> {
    match (i64::try_from(x.numer()), i64::try_from(x.denom())) {
        (Ok(num), Ok(den)) => Ok(RmRatio { num, den }),
        _ => Err(Error::NoValue {
            reason: "the exact result does not fit in an `rm_ratio`; use the plain form",
        }),
    }
}

// The core functions return errors and do not panic. A no_std static library must supply the final panic handler.
#[cfg(all(not(feature = "std"), not(test)))]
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

/// Caller-owned error details; numeric fields are valid only when their `set` bit is set.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidparticlesErrorDetail {
    /// The returned status code, or zero on success.
    pub code: i32,
    /// Validity bits for numeric fields; currently always zero.
    pub set: u32,
    /// Expected count, if its bit is set; otherwise zero.
    pub expected: u64,
    /// Found count, if its bit is set; otherwise zero.
    pub found: u64,
    /// Index, if its bit is set; otherwise zero.
    pub index: u64,
    /// Expected value, if its bit is set; otherwise zero.
    pub expected_value: f64,
    /// Found value, if its bit is set; otherwise zero.
    pub found_value: f64,
    /// Core field name as NUL-terminated UTF-8, with a zero-filled tail.
    pub field: [c_char; 32],
    /// Reason as NUL-terminated UTF-8, with a zero-filled tail.
    pub reason: [c_char; 128],
}

/// The expected count is valid.
pub const RM_FLUIDPARTICLES_DETAIL_EXPECTED: u32 = 1;
/// The found count is valid.
pub const RM_FLUIDPARTICLES_DETAIL_FOUND: u32 = 2;
/// The index is valid.
pub const RM_FLUIDPARTICLES_DETAIL_INDEX: u32 = 4;
/// The expected value is valid.
pub const RM_FLUIDPARTICLES_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found value is valid.
pub const RM_FLUIDPARTICLES_DETAIL_FOUND_VALUE: u32 = 16;

/// A compact error for the C boundary, without stored state.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

impl Fault {
    /// Builds zero-filled caller details, truncating text at UTF-8 character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmFluidparticlesErrorDetail {
        let mut detail = RmFluidparticlesErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}

fn copy_text(target: &mut [c_char], text: &str) {
    let mut length = text.len().min(target.len().saturating_sub(1));
    while !text.is_char_boundary(length) {
        length -= 1;
    }
    for (slot, byte) in target.iter_mut().zip(text.bytes().take(length)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}

/// Preserves the core error's field and reason alongside its C status code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } | Error::OutOfRange { name, reason } => {
            (*name, *reason)
        }
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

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
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(Fault {
            code: position_code(RM_FLUIDPARTICLES_NULL_POINTER, inputs.len().checked_sub(1)),
            field: "out",
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_FLUIDPARTICLES_PANIC,
            field: "",
            reason: "the library had an internal error",
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    let value = result.map_err(|e| fault_of(&e, inputs))?;
    // SAFETY: the caller guarantees aligned, writable, exclusive output storage.
    unsafe {
        out.write(value);
    }
    Ok(())
}

unsafe fn finish(result: Result<(), Fault>, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the caller guarantees aligned, writable, exclusive detail storage.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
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
        /// `detail` must be null or aligned and valid for a write of one detail struct,
        /// and must not overlap another argument (not checked). Each call in progress
        /// needs its own struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)+ out: *mut $ty, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
            // SAFETY: the exported function's caller guarantees valid output storage.
            let result = unsafe { scalar_result(out, &[$(stringify!($arg),)+ "out"], || $core($($arg),+)) };
            // SAFETY: the exported function's caller guarantees valid, separate detail storage.
            unsafe { finish(result, detail) }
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
scalar!("Computes the Almedeij dimensionless result (1).", rm_fluidparticles_almedeij_drag_coefficient, rm_fluidparticles_almedeij_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::almedeij_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the Ceylan dimensionless result (1).", rm_fluidparticles_ceylan_drag_coefficient, rm_fluidparticles_ceylan_drag_coefficient_f32, ricemath_fluid_particles::drag_curve::ceylan_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Cheng drag coefficient.", rm_fluidparticles_cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::cheng_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Khan-Richardson drag coefficient.", rm_fluidparticles_khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Swamee-Ojha drag coefficient.", rm_fluidparticles_swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Rouse drag coefficient.", rm_fluidparticles_rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::rouse_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the Engelund hansen dimensionless result (1).", rm_fluidparticles_engelund_hansen_drag_coefficient, rm_fluidparticles_engelund_hansen_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::engelund_hansen_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the Graf dimensionless result (1).", rm_fluidparticles_graf_drag_coefficient, rm_fluidparticles_graf_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::graf_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the Mikhailov freire dimensionless result (1).", rm_fluidparticles_mikhailov_freire_drag_coefficient, rm_fluidparticles_mikhailov_freire_drag_coefficient_f32, ricemath_fluid_particles::drag_simple::mikhailov_freire_drag_coefficient, re);
#[rustfmt::skip]
scalar!("Computes the dimensionless Haider-Levenspiel shape drag coefficient.", rm_fluidparticles_haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient, re, sphericity);
#[rustfmt::skip]
scalar!("Computes the dimensionless Ganser drag coefficient.", rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::ganser_drag_coefficient, re, sphericity);

#[rustfmt::skip]
scalar!("Computes ergun minimum fluidization reynolds (1).", rm_fluidparticles_ergun_minimum_fluidization_reynolds, rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds, ar, voidage, sphericity);
#[rustfmt::skip]
scalar!("Computes wen yu minimum fluidization reynolds (1).", rm_fluidparticles_wen_yu_minimum_fluidization_reynolds, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!("Computes chitester minimum fluidization reynolds (1).", rm_fluidparticles_chitester_minimum_fluidization_reynolds, rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!("Computes grace minimum fluidization reynolds (1).", rm_fluidparticles_grace_minimum_fluidization_reynolds, rm_fluidparticles_grace_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!("Computes the Wen yu voidage inertial dimensionless result (1).", rm_fluidparticles_wen_yu_voidage_inertial, rm_fluidparticles_wen_yu_voidage_inertial_f32, ricemath_fluid_particles::fluidization::wen_yu_voidage_inertial, sphericity);
#[rustfmt::skip]
scalar!("Computes the Wen yu voidage viscous dimensionless result (1).", rm_fluidparticles_wen_yu_voidage_viscous, rm_fluidparticles_wen_yu_voidage_viscous_f32, ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous, sphericity);
#[rustfmt::skip]
scalar!("Computes richardson zaki exponent (1).", rm_fluidparticles_richardson_zaki_exponent, rm_fluidparticles_richardson_zaki_exponent_f32, ricemath_fluid_particles::hindered::richardson_zaki_exponent, re, wall_ratio);
#[rustfmt::skip]
scalar!("Computes garside al dibouni exponent (1).", rm_fluidparticles_garside_al_dibouni_exponent, rm_fluidparticles_garside_al_dibouni_exponent_f32, ricemath_fluid_particles::hindered::garside_al_dibouni_exponent, re);
#[rustfmt::skip]
scalar!("Computes rowe exponent (1).", rm_fluidparticles_rowe_exponent, rm_fluidparticles_rowe_exponent_f32, ricemath_fluid_particles::hindered::rowe_exponent, re);
#[rustfmt::skip]
scalar!("Computes hindered settling velocity (m/s).", rm_fluidparticles_hindered_settling_velocity, rm_fluidparticles_hindered_settling_velocity_f32, ricemath_fluid_particles::hindered::hindered_settling_velocity, v_terminal, voidage, n);
#[rustfmt::skip]
scalar!("Computes expanded bed voidage (1).", rm_fluidparticles_expanded_bed_voidage, rm_fluidparticles_expanded_bed_voidage_f32, ricemath_fluid_particles::hindered::expanded_bed_voidage, velocity, v_terminal, n);
#[rustfmt::skip]
scalar!("Computes ergun pressure gradient (Pa/m).", rm_fluidparticles_ergun_pressure_gradient, rm_fluidparticles_ergun_pressure_gradient_f32, ricemath_fluid_particles::packed_bed::ergun_pressure_gradient, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
scalar!("Computes kta pressure gradient (Pa/m).", rm_fluidparticles_kta_pressure_gradient, rm_fluidparticles_kta_pressure_gradient_f32, ricemath_fluid_particles::packed_bed::kta_pressure_gradient, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
scalar!("Computes kozeny carman pressure gradient (Pa/m).", rm_fluidparticles_kozeny_carman_pressure_gradient, rm_fluidparticles_kozeny_carman_pressure_gradient_f32, ricemath_fluid_particles::packed_bed::kozeny_carman_pressure_gradient, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
scalar!("Computes ergun superficial velocity (m/s).", rm_fluidparticles_ergun_superficial_velocity, rm_fluidparticles_ergun_superficial_velocity_f32, ricemath_fluid_particles::packed_bed::ergun_superficial_velocity, diameter, voidage, gradient, rho_fluid, mu);
#[rustfmt::skip]
scalar!("Computes stokes relaxation time (s).", rm_fluidparticles_stokes_relaxation_time, rm_fluidparticles_stokes_relaxation_time_f32, ricemath_fluid_particles::transient::stokes_relaxation_time, diameter, rho_particle, mu);
#[rustfmt::skip]
scalar!("Computes stokes transient velocity (m/s).", rm_fluidparticles_stokes_transient_velocity, rm_fluidparticles_stokes_transient_velocity_f32, ricemath_fluid_particles::transient::stokes_transient_velocity, time, tau, v0, v_terminal);
#[rustfmt::skip]
scalar!("Computes stokes transient distance (m).", rm_fluidparticles_stokes_transient_distance, rm_fluidparticles_stokes_transient_distance_f32, ricemath_fluid_particles::transient::stokes_transient_distance, time, tau, v0, v_terminal);
#[rustfmt::skip]
scalar!("Computes stokes terminal velocity (m/s).", rm_fluidparticles_stokes_terminal_velocity, rm_fluidparticles_stokes_terminal_velocity_f32, ricemath_fluid_particles::terminal::stokes_terminal_velocity, diameter, rho_particle, rho_fluid, mu, g);

#[rustfmt::skip]
scalar!("Computes the pressure drop across a fluidized bed.", rm_fluidparticles_fluidized_bed_pressure_drop, rm_fluidparticles_fluidized_bed_pressure_drop_f32, ricemath_fluid_particles::fluidization::fluidized_bed_pressure_drop, height, voidage, rho_particle, rho_fluid, g);
#[rustfmt::skip]
scalar!("Computes the bed height after expansion.", rm_fluidparticles_bed_height_at_voidage, rm_fluidparticles_bed_height_at_voidage_f32, ricemath_fluid_particles::fluidization::bed_height_at_voidage, height0, voidage0, voidage);
#[rustfmt::skip]
scalar!("Computes the Richardson dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_richardson_minimum_fluidization_reynolds, rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!("Computes the Saxena Vogel dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!("Computes the Babu dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_babu_minimum_fluidization_reynolds, rm_fluidparticles_babu_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds, ar);
#[rustfmt::skip]
scalar!("Computes the Thonglimp dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_thonglimp_minimum_fluidization_reynolds, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32, ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds, ar);

macro_rules! law {
    ($doc:literal, $c64:ident, $c32:ident, $core:path, $($arg:ident),+) => {
        law!(@one $doc, $c64, f64, $core, $($arg),+);
        law!(@one $doc, $c32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// A non-null `out` must be aligned, writable and exclusive for one result.
        /// `detail` must be null or aligned, writable and exclusive for one detail struct,
        /// separate from other arguments. Each call in progress needs its own storage.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(law: i32, sphericity: $ty, $($arg: $ty,)+ out: *mut $ty, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
            // SAFETY: the caller guarantees aligned, writable, exclusive output storage.
            let result = unsafe { scalar_result(out, &["law", "sphericity", $(stringify!($arg),)+ "out"], || {
                $core(law_of(law, sphericity)?, $($arg),+)
            }) };
            // SAFETY: the caller guarantees valid, separate detail storage or null.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
law!("Computes the selected drag coefficient (1).", rm_fluidparticles_drag_coefficient, rm_fluidparticles_drag_coefficient_f32, ricemath_fluid_particles::law::drag_coefficient, re);
#[rustfmt::skip]
law!("Computes settling velocity with the selected drag law (m/s).", rm_fluidparticles_settling_velocity, rm_fluidparticles_settling_velocity_f32, ricemath_fluid_particles::law::settling_velocity, diameter, rho_particle, rho_fluid, mu, g);

/// Gives the drag coefficient at `re` (1); `ctx` is passed unchanged.
/// The callback must not unwind.
pub type RmFluidparticlesDragFn<T> = Option<unsafe extern "C" fn(re: T, ctx: *mut c_void) -> T>;

macro_rules! drag_callback {
    ($doc:literal, $c64:ident, $c32:ident, $core:path, $($arg:ident),+) => {
        drag_callback!(@one $doc, $c64, f64, $core, $($arg),+);
        drag_callback!(@one $doc, $c32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `drag` must be null or a valid callback that must not unwind. The caller
        /// guarantees that `ctx` is valid for the callback; null context is allowed.
        /// A non-null `out` must be aligned, writable and exclusive for one result.
        /// `detail` must be null or aligned, writable and exclusive for one detail struct,
        /// separate from other arguments. Each call in progress needs its own storage.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(drag: RmFluidparticlesDragFn<$ty>, ctx: *mut c_void, $($arg: $ty,)+ out: *mut $ty, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
            let result = if let Some(drag) = drag {
                let callback = |re| {
                    // SAFETY: the caller guarantees a valid callback and context.
                    let cd = unsafe { drag(re, ctx) };
                    if cd.is_finite() {
                        Ok(cd)
                    } else {
                        Err(Error::NoValue { reason: "the drag callback gave a value that is not finite" })
                    }
                };
                // SAFETY: the caller guarantees aligned, writable, exclusive output storage.
                unsafe { scalar_result(out, &["drag", "ctx", $(stringify!($arg),)+ "out"], || $core($($arg,)+ callback)) }
            } else {
                Err(Fault { code: 261, field: "drag", reason: "the pointer is null" })
            };
            // SAFETY: the caller guarantees valid, separate detail storage or null.
            unsafe { finish(result, detail) }
        }
    };
}

#[rustfmt::skip]
drag_callback!("Computes terminal Reynolds number with a C drag callback (1).", rm_fluidparticles_terminal_reynolds_number, rm_fluidparticles_terminal_reynolds_number_f32, ricemath_fluid_particles::terminal::terminal_reynolds_number, ar, re_max);
#[rustfmt::skip]
drag_callback!("Computes terminal velocity with a C drag callback (m/s).", rm_fluidparticles_terminal_velocity, rm_fluidparticles_terminal_velocity_f32, ricemath_fluid_particles::terminal::terminal_velocity, diameter, rho_particle, rho_fluid, mu, g, re_max);
#[rustfmt::skip]
scalar!("Computes the Francis wall factor (1).", rm_fluidparticles_francis_wall_factor, rm_fluidparticles_francis_wall_factor_f32, ricemath_fluid_particles::hindered::francis_wall_factor, wall_ratio);
#[rustfmt::skip]
scalar!("Computes the Haberman-Sayre wall factor (1).", rm_fluidparticles_haberman_sayre_wall_factor, rm_fluidparticles_haberman_sayre_wall_factor_f32, ricemath_fluid_particles::hindered::haberman_sayre_wall_factor, wall_ratio);
#[rustfmt::skip]
scalar!("Computes the Munroe wall factor (1).", rm_fluidparticles_munroe_wall_factor, rm_fluidparticles_munroe_wall_factor_f32, ricemath_fluid_particles::hindered::munroe_wall_factor, wall_ratio);
#[rustfmt::skip]
scalar!("Computes the Di Felice wall factor (1).", rm_fluidparticles_di_felice_wall_factor, rm_fluidparticles_di_felice_wall_factor_f32, ricemath_fluid_particles::hindered::di_felice_wall_factor, re, wall_ratio);
#[rustfmt::skip]
scalar!("Computes the dimensionless diameter (1).", rm_fluidparticles_dimensionless_diameter, rm_fluidparticles_dimensionless_diameter_f32, ricemath_fluid_particles::numbers::dimensionless_diameter, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
scalar!("Computes the dimensionless velocity (1).", rm_fluidparticles_dimensionless_velocity, rm_fluidparticles_dimensionless_velocity_f32, ricemath_fluid_particles::numbers::dimensionless_velocity, velocity, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
scalar!("Computes the Stokes number (1).", rm_fluidparticles_stokes_number, rm_fluidparticles_stokes_number_f32, ricemath_fluid_particles::numbers::stokes_number, velocity, diameter, rho_particle, mu, length);
#[rustfmt::skip]
scalar!("Computes the Ferguson-Church dimensionless velocity (1).", rm_fluidparticles_ferguson_church_dimensionless_velocity, rm_fluidparticles_ferguson_church_dimensionless_velocity_f32, ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity, d_star, c1, c2);
#[rustfmt::skip]
scalar!("Computes the Hadamard-Rybczynski factor (1).", rm_fluidparticles_hadamard_rybczynski_factor, rm_fluidparticles_hadamard_rybczynski_factor_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor, viscosity_ratio);
#[rustfmt::skip]
scalar!("Computes the Hadamard-Rybczynski drag coefficient (1).", rm_fluidparticles_hadamard_rybczynski_drag_coefficient, rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient, re, viscosity_ratio);
#[rustfmt::skip]
scalar!("Computes the Hadamard-Rybczynski terminal velocity (m/s).", rm_fluidparticles_hadamard_rybczynski_terminal_velocity, rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity, diameter, rho_particle, rho_fluid, mu, mu_particle, g);
#[rustfmt::skip]
scalar!("Computes the Holzer-Sommerfeld drag coefficient (1).", rm_fluidparticles_holzer_sommerfeld_drag_coefficient, rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient, re, sphericity, crosswise_sphericity);
#[rustfmt::skip]
scalar!("Computes the Tran-Cong drag coefficient (1).", rm_fluidparticles_tran_cong_drag_coefficient, rm_fluidparticles_tran_cong_drag_coefficient_f32, ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient, re, diameter_ratio, circularity);

// Particle motion: Basset history force and one trajectory step.
fn null_fault(inputs: &[&str], field: &'static str) -> Fault {
    Fault {
        code: position_code(
            RM_FLUIDPARTICLES_NULL_POINTER,
            inputs.iter().position(|input| *input == field),
        ),
        field,
        reason: "the pointer is null",
    }
}

fn guarded<R>(call: impl FnOnce() -> Result<R, Error>, inputs: &[&str]) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_FLUIDPARTICLES_PANIC,
            field: "",
            reason: "the library had an internal error",
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| fault_of(&e, inputs))
}

macro_rules! particle_motion {
    ($c64:ident, $c32:ident, $b64:ident, $b32:ident) => {
        particle_motion!(@one $b64, $c64, f64);
        particle_motion!(@one $b32, $c32, f32);
    };
    (@one $basset:ident, $step:ident, $ty:ty) => {
        /// Computes the Basset history force (N) from `n` samples of relative velocity (m/s).
        ///
        /// # Safety
        /// `relative_velocity` must be null or valid for `n` reads. A non-null `out` must be
        /// aligned, writable and exclusive for one result. `detail` must be null or aligned,
        /// writable and exclusive for one detail struct, separate from other arguments.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $basset(relative_velocity: *const $ty, n: usize, dt: $ty, diameter: $ty, rho_fluid: $ty, mu: $ty, out: *mut $ty, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
            const INPUTS: &[&str] = &["relative_velocity", "n", "dt", "diameter", "rho_fluid", "mu", "out"];
            let result = if relative_velocity.is_null() {
                Err(null_fault(INPUTS, "relative_velocity"))
            } else {
                // SAFETY: the caller guarantees `n` readable values.
                let samples = unsafe { core::slice::from_raw_parts(relative_velocity, n) };
                // SAFETY: the caller guarantees aligned, writable, exclusive output storage.
                unsafe { scalar_result(out, INPUTS, || ricemath_fluid_particles::particle_motion::basset_history_force(samples, dt, diameter, rho_fluid, mu)) }
            };
            // SAFETY: the caller guarantees valid, separate detail storage or null.
            unsafe { finish(result, detail) }
        }

        /// Advances `state` `[x, y, vx, vy]` by one step `dt` (s) with a C drag callback.
        /// `fluid_velocity` has 2 values and `out` has room for 4 values.
        ///
        /// # Safety
        /// `drag` must be null or a valid callback that must not unwind; an error in the
        /// callback must not cross this call. `state` must be valid for 4 reads and
        /// `fluid_velocity` for 2 reads. A non-null `out` must be aligned, writable and
        /// exclusive for 4 values. `detail` must be null or aligned, writable and exclusive.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $step(drag: RmFluidparticlesDragFn<$ty>, ctx: *mut c_void, state: *const $ty, diameter: $ty, rho_particle: $ty, rho_fluid: $ty, mu: $ty, g: $ty, fluid_velocity: *const $ty, dt: $ty, out: *mut $ty, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
            const INPUTS: &[&str] = &["drag", "ctx", "state", "diameter", "rho_particle", "rho_fluid", "mu", "g", "fluid_velocity", "dt", "out"];
            let result = if drag.is_none() {
                Err(null_fault(INPUTS, "drag"))
            } else if state.is_null() {
                Err(null_fault(INPUTS, "state"))
            } else if fluid_velocity.is_null() {
                Err(null_fault(INPUTS, "fluid_velocity"))
            } else if out.is_null() {
                Err(null_fault(INPUTS, "out"))
            } else {
                // SAFETY: the caller guarantees 4 and 2 readable values.
                let (state, flow) = unsafe { (*state.cast::<[$ty; 4]>(), *fluid_velocity.cast::<[$ty; 2]>()) };
                let sphere = ricemath_fluid_particles::particle_motion::SphereInFluid { diameter, rho_particle, rho_fluid, mu, g, fluid_velocity: flow };
                let callback = |re: $ty| {
                    // SAFETY: the caller guarantees a valid callback and context.
                    let cd = unsafe { drag.map_or(0.0, |f| f(re, ctx)) };
                    if cd.is_finite() {
                        Ok(cd)
                    } else {
                        Err(Error::NoValue { reason: "the drag callback gave a value that is not finite" })
                    }
                };
                guarded(|| ricemath_fluid_particles::particle_motion::particle_trajectory_step(state, sphere, dt, callback), INPUTS).map(|next| {
                    // SAFETY: the caller guarantees aligned, writable, exclusive room for 4 values.
                    unsafe { out.cast::<[$ty; 4]>().write(next) }
                })
            };
            // SAFETY: the caller guarantees valid, separate detail storage or null.
            unsafe { finish(result, detail) }
        }
    };
}

particle_motion!(
    rm_fluidparticles_particle_trajectory_step,
    rm_fluidparticles_particle_trajectory_step_f32,
    rm_fluidparticles_basset_history_force,
    rm_fluidparticles_basset_history_force_f32
);

// X34: non-Newtonian fluids, bubbles and drops, random-bed voidage.
#[rustfmt::skip]
scalar!("Computes the power-law particle Reynolds number.", rm_fluidparticles_power_law_particle_reynolds_number, rm_fluidparticles_power_law_particle_reynolds_number_f32, ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number, velocity, diameter, rho_fluid, consistency, flow_index);

#[rustfmt::skip]
scalar!("Computes the power-law drag coefficient (AMU form).", rm_fluidparticles_power_law_drag_coefficient_amu, rm_fluidparticles_power_law_drag_coefficient_amu_f32, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu, re, flow_index);

#[rustfmt::skip]
scalar!("Computes the power-law drag coefficient (KMY form).", rm_fluidparticles_power_law_drag_coefficient_kmy, rm_fluidparticles_power_law_drag_coefficient_kmy_f32, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy, re, flow_index);

#[rustfmt::skip]
scalar!("Computes the power-law terminal velocity (AMU form).", rm_fluidparticles_power_law_terminal_velocity_amu, rm_fluidparticles_power_law_terminal_velocity_amu_f32, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu, diameter, rho_particle, rho_fluid, consistency, flow_index, g);

#[rustfmt::skip]
scalar!("Computes the power-law terminal velocity (KMY form).", rm_fluidparticles_power_law_terminal_velocity_kmy, rm_fluidparticles_power_law_terminal_velocity_kmy_f32, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy, diameter, rho_particle, rho_fluid, consistency, flow_index, g);

#[rustfmt::skip]
scalar!("Computes the dimensionless gravity yield number.", rm_fluidparticles_gravity_yield_number, rm_fluidparticles_gravity_yield_number_f32, ricemath_fluid_particles::non_newtonian::gravity_yield_number, yield_stress, diameter, rho_particle, rho_fluid, g);

#[rustfmt::skip]
scalar!("Computes the dimensionless Eotvos number.", rm_fluidparticles_eotvos_number, rm_fluidparticles_eotvos_number_f32, ricemath_fluid_particles::fluid_particle::eotvos_number, diameter, rho_particle, rho_fluid, surface_tension, g);

#[rustfmt::skip]
scalar!("Computes the dimensionless Morton number.", rm_fluidparticles_morton_number, rm_fluidparticles_morton_number_f32, ricemath_fluid_particles::fluid_particle::morton_number, rho_particle, rho_fluid, mu, surface_tension, g);

#[rustfmt::skip]
scalar!("Computes the Mendelson bubble rise velocity.", rm_fluidparticles_mendelson_bubble_velocity, rm_fluidparticles_mendelson_bubble_velocity_f32, ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity, diameter, rho_fluid, surface_tension, g);

#[rustfmt::skip]
scalar!("Computes the Davies-Taylor bubble rise velocity.", rm_fluidparticles_davies_taylor_bubble_velocity, rm_fluidparticles_davies_taylor_bubble_velocity_f32, ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity, curvature_radius, g);

#[rustfmt::skip]
scalar!("Computes the Tomiyama bubble drag coefficient, clean liquid.", rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean, re, eotvos);

#[rustfmt::skip]
scalar!("Computes the Tomiyama bubble drag coefficient, contaminated liquid.", rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated, re, eotvos);

#[rustfmt::skip]
scalar!("Computes the Ishii-Zuber distorted-bubble drag coefficient.", rm_fluidparticles_distorted_drag_coefficient_ishii_zuber, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32, ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber, eotvos);

#[rustfmt::skip]
scalar!("Computes the Grace terminal velocity of a bubble or drop.", rm_fluidparticles_grace_terminal_velocity, rm_fluidparticles_grace_terminal_velocity_f32, ricemath_fluid_particles::fluid_particle::grace_terminal_velocity, diameter, rho_particle, rho_fluid, mu, surface_tension, g);

#[rustfmt::skip]
scalar!("Computes the Jeschar random-bed voidage.", rm_fluidparticles_random_bed_voidage_jeschar, rm_fluidparticles_random_bed_voidage_jeschar_f32, ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar, diameter_ratio);

#[rustfmt::skip]
scalar!("Computes the Dixon random-bed voidage.", rm_fluidparticles_random_bed_voidage_dixon, rm_fluidparticles_random_bed_voidage_dixon_f32, ricemath_fluid_particles::random_bed::random_bed_voidage_dixon, diameter_ratio);

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! export_contract {
        ($test:ident, $ty:ty, $call:ident, $module:ident, $name:ident, $valid:expr, $field:literal) => {
            // Given scalar input, when C is called, then bits, details and output preservation match the core.
            #[test]
            fn $test() {
                let mut out: $ty = -17.0; let mut detail = dirty_detail();
                let expected = ricemath_fluid_particles::$module::$name::<$ty>($valid).unwrap();
                // SAFETY: output and detail are separate, aligned, writable storage.
                assert_eq!(unsafe { $call($valid, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.to_bits(), expected.to_bits()); check_detail(&detail, 0, "", "");
                for input in [0.0, -1.0, <$ty>::NAN, <$ty>::INFINITY] {
                    out = -17.0; detail = dirty_detail();
                    let error = ricemath_fluid_particles::$module::$name::<$ty>(input).unwrap_err();
                    let expected_detail = fault_of(&error, &[$field, "out"]).detail();
                    for pointer in [&raw mut detail, core::ptr::null_mut()] {
                        // SAFETY: output is writable; detail is separate writable storage or null.
                        assert_eq!(unsafe { $call(input, &raw mut out, pointer) }, 257);
                        assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                    }
                    assert_eq!(detail, expected_detail); check_text(&detail.field, $field);
                }
                for input in [$valid, <$ty>::NAN] {
                    // SAFETY: null output is checked; detail is separate writable storage.
                    assert_eq!(unsafe { $call(input, core::ptr::null_mut(), &raw mut detail) }, 517);
                    check_detail(&detail, 517, "out", "the pointer is null");
                }
            }
        };
    }
    macro_rules! export_contract_pair {
        ($name:ident, $c64:ident, $c32:ident, $module:ident, $valid:expr, $field:literal) => {
            mod $name {
                use super::*;
                export_contract!(double, f64, $c64, $module, $name, $valid, $field);
                export_contract!(single, f32, $c32, $module, $name, $valid, $field);
            }
        };
    }
    export_contract_pair!(almedeij_drag_coefficient, rm_fluidparticles_almedeij_drag_coefficient, rm_fluidparticles_almedeij_drag_coefficient_f32, drag_curve, 1.0, "re");
    export_contract_pair!(ceylan_drag_coefficient, rm_fluidparticles_ceylan_drag_coefficient, rm_fluidparticles_ceylan_drag_coefficient_f32, drag_curve, 1.0, "re");
    export_contract_pair!(engelund_hansen_drag_coefficient, rm_fluidparticles_engelund_hansen_drag_coefficient, rm_fluidparticles_engelund_hansen_drag_coefficient_f32, drag_simple, 1.0, "re");
    export_contract_pair!(graf_drag_coefficient, rm_fluidparticles_graf_drag_coefficient, rm_fluidparticles_graf_drag_coefficient_f32, drag_simple, 1.0, "re");
    export_contract_pair!(mikhailov_freire_drag_coefficient, rm_fluidparticles_mikhailov_freire_drag_coefficient, rm_fluidparticles_mikhailov_freire_drag_coefficient_f32, drag_simple, 1.0, "re");
    export_contract_pair!(wen_yu_voidage_inertial, rm_fluidparticles_wen_yu_voidage_inertial, rm_fluidparticles_wen_yu_voidage_inertial_f32, fluidization, 1.0, "sphericity");
    export_contract_pair!(wen_yu_voidage_viscous, rm_fluidparticles_wen_yu_voidage_viscous, rm_fluidparticles_wen_yu_voidage_viscous_f32, fluidization, 1.0, "sphericity");

    // Given valid and invalid inputs, when exported, then both precisions preserve the core contract.
    macro_rules! fluidization_contract {
        ($test:ident, $ty:ty, $call:ident, $name:ident, ($($valid:expr),+),
         ($($bad:expr),+), [$($field:literal),+], $code:literal, $error_field:literal, $null:literal) => {
            #[test]
            fn $test() {
                let mut out: $ty = -17.0;
                let mut detail = dirty_detail();
                let expected = ricemath_fluid_particles::fluidization::$name::<$ty>($($valid),+).unwrap();
                // SAFETY: output and detail are separate, aligned, writable storage.
                assert_eq!(unsafe { $call($($valid),+, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.to_bits(), expected.to_bits());
                check_detail(&detail, 0, "", "");
                out = -17.0;
                let error = ricemath_fluid_particles::fluidization::$name::<$ty>($($bad),+).unwrap_err();
                let expected_detail = fault_of(&error, &[$($field),+, "out"]).detail();
                for pointer in [&raw mut detail, core::ptr::null_mut()] {
                    // SAFETY: output is writable; detail is separate writable storage or null.
                    assert_eq!(unsafe { $call($($bad),+, &raw mut out, pointer) }, $code);
                    assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                }
                assert_eq!(detail, expected_detail);
                check_text(&detail.field, $error_field);
                // SAFETY: null output is checked; detail is separate writable storage.
                assert_eq!(unsafe { $call($($valid),+, core::ptr::null_mut(), &raw mut detail) }, $null);
                check_detail(&detail, $null, "out", "the pointer is null");
                // SAFETY: null output takes precedence over invalid inputs; detail is writable.
                assert_eq!(unsafe { $call($($bad),+, core::ptr::null_mut(), &raw mut detail) }, $null);
                check_detail(&detail, $null, "out", "the pointer is null");
            }
        };
    }
    macro_rules! fluidization_contract_pair {
        ($name:ident, $c64:ident, $c32:ident, $valid:tt, $bad:tt, $fields:tt,
         $code:literal, $field:literal, $null:literal) => {
            mod $name {
                use super::*;
                fluidization_contract!(double, f64, $c64, $name, $valid, $bad, $fields, $code, $field, $null);
                fluidization_contract!(single, f32, $c32, $name, $valid, $bad, $fields, $code, $field, $null);
            }
        };
    }
    fluidization_contract_pair!(fluidized_bed_pressure_drop, rm_fluidparticles_fluidized_bed_pressure_drop, rm_fluidparticles_fluidized_bed_pressure_drop_f32, (1.0, 0.4, 2650.0, 1000.0, 9.80665), (1.0, 0.4, 1000.0, 1000.0, 9.80665), ["height", "voidage", "rho_particle", "rho_fluid", "g"], 769, "rho_particle", 1541);
    fluidization_contract_pair!(bed_height_at_voidage, rm_fluidparticles_bed_height_at_voidage, rm_fluidparticles_bed_height_at_voidage_f32, (2.0, 0.4, 0.6), (2.0, 0.4, 1.0), ["height0", "voidage0", "voidage"], 769, "voidage", 1029);
    fluidization_contract_pair!(richardson_minimum_fluidization_reynolds, rm_fluidparticles_richardson_minimum_fluidization_reynolds, rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32, (1.0), (-1.0), ["ar"], 257, "ar", 517);
    fluidization_contract_pair!(saxena_vogel_minimum_fluidization_reynolds, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32, (1.0), (-1.0), ["ar"], 257, "ar", 517);
    fluidization_contract_pair!(babu_minimum_fluidization_reynolds, rm_fluidparticles_babu_minimum_fluidization_reynolds, rm_fluidparticles_babu_minimum_fluidization_reynolds_f32, (1.0), (-1.0), ["ar"], 257, "ar", 517);
    fluidization_contract_pair!(thonglimp_minimum_fluidization_reynolds, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32, (1.0), (-1.0), ["ar"], 257, "ar", 517);

    macro_rules! check_parity {
        ($test:ident, $ty:ty, $call:ident, $module:ident, $name:ident, ($($arg:expr),+)) => {
            #[test]
            fn $test() {
                let mut out: $ty = -17.0;
                let expected = ricemath_fluid_particles::$module::$name::<$ty>($($arg),+);
                // SAFETY: out is an aligned, live, exclusively borrowed scalar.
                let status = unsafe { $call($($arg),+, &raw mut out, core::ptr::null_mut()) };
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
                assert_eq!(unsafe { $stokes(0.5, &raw mut out, core::ptr::null_mut()) }, 0);
                assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                for (re, code) in [(2.0, 258), (0.0, 257), (<$ty>::NAN, 257)] {
                    // SAFETY: out is live, aligned, writable, and exclusive for this call.
                    assert_eq!(unsafe { $stokes(re, &raw mut out, core::ptr::null_mut()) }, code);
                    assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                }
                for (shape, code) in [(1.5, 513), (0.05, 514)] {
                    // SAFETY: out is live, aligned, writable, and exclusive for this call.
                    assert_eq!(unsafe { $ganser(1.0, shape, &raw mut out, core::ptr::null_mut()) }, code);
                    assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                }
                // SAFETY: out is live, aligned, writable, and exclusive for this call.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.0, 9.8, &raw mut out, core::ptr::null_mut()) }, 1025);
                assert_eq!(out.to_bits(), { let value: $ty = 48.0; value.to_bits() });
                // SAFETY: null is explicitly accepted and rejected before any write.
                assert_eq!(unsafe { $stokes(0.5, core::ptr::null_mut(), core::ptr::null_mut()) }, 517);
                // SAFETY: null is explicitly accepted and rejected before any write.
                assert_eq!(unsafe { $ar(0.001, 2650.0, 1000.0, 0.001, 9.8, core::ptr::null_mut(), core::ptr::null_mut()) }, 1541);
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
        macro_rules! check_panic {
            ($ty:ty) => {{
                let mut out: $ty = 19.0;
                // SAFETY: out is aligned, writable, and exclusive throughout the call.
                let result = unsafe { scalar_result(&raw mut out, &["out"], || panic!("test panic")) };
                let mut detail = dirty_detail();
                // SAFETY: detail is aligned, writable and exclusive.
                let code = unsafe { finish(result, &raw mut detail) };
                assert_eq!(code, RM_FLUIDPARTICLES_PANIC);
                check_detail(&detail, 6, "", "the library had an internal error");
                assert_eq!(out.to_bits(), { let marker: $ty = 19.0; marker.to_bits() });
            }};
        }
        check_panic!(f64);
        check_panic!(f32);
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
        let text = "éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé";
        let mut bytes = [0; 128];
        copy_text(&mut bytes, text);
        check_text(&bytes, "ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé");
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

    // Given valid fixture inputs, when exported, then both precisions match the core bits.
    parity!(ergun_minimum_fluidization_reynolds, rm_fluidparticles_ergun_minimum_fluidization_reynolds, rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32, fluidization, (0.0, 0.4, 1.0));
    parity!(wen_yu_minimum_fluidization_reynolds, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32, fluidization, (0.0));
    parity!(chitester_minimum_fluidization_reynolds, rm_fluidparticles_chitester_minimum_fluidization_reynolds, rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32, fluidization, (0.0));
    parity!(grace_minimum_fluidization_reynolds, rm_fluidparticles_grace_minimum_fluidization_reynolds, rm_fluidparticles_grace_minimum_fluidization_reynolds_f32, fluidization, (0.0));
    parity!(richardson_zaki_exponent, rm_fluidparticles_richardson_zaki_exponent, rm_fluidparticles_richardson_zaki_exponent_f32, hindered, (0.0, 0.0));
    parity!(garside_al_dibouni_exponent, rm_fluidparticles_garside_al_dibouni_exponent, rm_fluidparticles_garside_al_dibouni_exponent_f32, hindered, (0.0));
    parity!(rowe_exponent, rm_fluidparticles_rowe_exponent, rm_fluidparticles_rowe_exponent_f32, hindered, (0.0));
    parity!(hindered_settling_velocity, rm_fluidparticles_hindered_settling_velocity, rm_fluidparticles_hindered_settling_velocity_f32, hindered, (0.01, 0.001, 0.0));
    parity!(expanded_bed_voidage, rm_fluidparticles_expanded_bed_voidage, rm_fluidparticles_expanded_bed_voidage_f32, hindered, (0.0, 0.01, 2.39));
    parity!(ergun_pressure_gradient, rm_fluidparticles_ergun_pressure_gradient, rm_fluidparticles_ergun_pressure_gradient_f32, packed_bed, (0.0001, 0.36, 0.0, 1000.0, 0.001));
    parity!(kta_pressure_gradient, rm_fluidparticles_kta_pressure_gradient, rm_fluidparticles_kta_pressure_gradient_f32, packed_bed, (0.0001, 0.36, 0.1, 1000.0, 0.001));
    parity!(kozeny_carman_pressure_gradient, rm_fluidparticles_kozeny_carman_pressure_gradient, rm_fluidparticles_kozeny_carman_pressure_gradient_f32, packed_bed, (0.0001, 0.36, 0.0, 1000.0, 0.001));
    parity!(ergun_superficial_velocity, rm_fluidparticles_ergun_superficial_velocity, rm_fluidparticles_ergun_superficial_velocity_f32, packed_bed, (0.0001, 0.36, 0.0, 1000.0, 0.001));
    parity!(stokes_relaxation_time, rm_fluidparticles_stokes_relaxation_time, rm_fluidparticles_stokes_relaxation_time_f32, transient, (1e-06, 2650.0, 0.001));
    parity!(stokes_transient_velocity, rm_fluidparticles_stokes_transient_velocity, rm_fluidparticles_stokes_transient_velocity_f32, transient, (0.0, 0.001, 0.0, 0.1));
    parity!(stokes_transient_distance, rm_fluidparticles_stokes_transient_distance, rm_fluidparticles_stokes_transient_distance_f32, transient, (0.0, 0.001, 0.0, 0.1));
    parity!(stokes_terminal_velocity, rm_fluidparticles_stokes_terminal_velocity, rm_fluidparticles_stokes_terminal_velocity_f32, terminal, (1e-06, 2650.0, 1000.0, 0.001, 9.80665));

    macro_rules! settling_checks {
        ($test:ident, $ty:ty, $coefficient:ident, $velocity:ident, $re:ident, $terminal:ident, $rz:ident, $scalar:ident) => {
            // Given C laws and callbacks, when evaluated, then values, failures and details match the contract.
            #[test]
            fn $test() {
                use core::ptr::null_mut as null;
                unsafe extern "C" fn stokes(re: $ty, ctx: *mut core::ffi::c_void) -> $ty {
                    assert!(ctx.is_null());
                    24.0 / re
                }
                unsafe extern "C" fn core_stokes(re: $ty, _: *mut core::ffi::c_void) -> $ty {
                    ricemath_fluid_particles::stokes_drag_coefficient(re).unwrap_or(<$ty>::NAN)
                }
                unsafe extern "C" fn nan(_: $ty, _: *mut core::ffi::c_void) -> $ty { <$ty>::NAN }
                unsafe extern "C" fn contextual_stokes(re: $ty, ctx: *mut core::ffi::c_void) -> $ty {
                    // SAFETY: the test passes a live, aligned coefficient as context.
                    let coefficient = unsafe { *ctx.cast::<$ty>() };
                    coefficient / re
                }
                unsafe extern "C" fn counted_drag(_: $ty, ctx: *mut core::ffi::c_void) -> $ty {
                    // SAFETY: the test passes a live, aligned, exclusive call counter.
                    let calls = unsafe { &mut *ctx.cast::<u32>() };
                    *calls += 1;
                    <$ty>::NAN
                }
                let mut out: $ty = -17.0;
                let mut detail = dirty_detail();
                let nan_drag: RmFluidparticlesDragFn<$ty> = Some(nan);
                for law in 0..12 {
                    let shape = if law >= 10 { 0.7 } else { <$ty>::NAN };
                    let expected = ricemath_fluid_particles::drag_coefficient(law_of(law, shape).unwrap(), 0.5).unwrap();
                    // SAFETY: out and detail are separate aligned, exclusive live storage.
                    assert_eq!(unsafe { $coefficient(law, shape, 0.5, &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(out.to_bits(), expected.to_bits());
                    check_detail(&detail, 0, "", "");
                }
                out = -17.0;
                for (law, shape, code) in [(12, 0.7, 257), (11, 0.05, 514)] {
                    // SAFETY: out is aligned, writable and exclusive; null detail is accepted.
                    assert_eq!(unsafe { $coefficient(law, shape, 0.5, &raw mut out, null()) }, code);
                    assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                }
                // SAFETY: out is aligned, writable and exclusive; null detail is accepted.
                assert_eq!(unsafe { $rz(1.0, <$ty>::NAN, &raw mut out, null()) }, 513);
                assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                for detail_ptr in [&raw mut detail, null()] {
                    // SAFETY: pointers refer to separate live storage or are accepted nulls.
                    assert_eq!(unsafe { $coefficient(12, 0.7, 0.5, &raw mut out, detail_ptr) }, 257);
                }
                check_detail(&detail, 257, "law", "must be a drag law code from 0 to 11");
                for (drag, code, field, reason) in [
                    (None, 261, "drag", "the pointer is null"),
                    (nan_drag, 3, "", "the drag callback gave a value that is not finite"),
                ] {
                    for detail_ptr in [&raw mut detail, null()] {
                        // SAFETY: output/detail are separate storage; callback is valid or checked null.
                        assert_eq!(unsafe { $re(drag, null(), 9.0, 1.0, &raw mut out, detail_ptr) }, code);
                    }
                    check_detail(&detail, code, field, reason);
                    assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                }
                // SAFETY: valid callback and output, with accepted null context and detail.
                assert_eq!(unsafe { $re(Some(stokes), null(), -1.0, 1.0, &raw mut out, null()) }, 769);
                assert_eq!(out.to_bits(), { let marker: $ty = -17.0; marker.to_bits() });
                // SAFETY: valid callback and separate output/detail storage; null context is accepted.
                assert_eq!(unsafe { $re(Some(stokes), null(), 9.0, 1.0, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.to_bits(), { let value: $ty = 0.5; value.to_bits() });
                check_detail(&detail, 0, "", "");
                // SAFETY: out is valid and exclusive, null detail is accepted.
                assert_eq!(unsafe { $velocity(0, <$ty>::NAN, 0.5, 3.0, 1.0, 0.5, 18.0, &raw mut out, null()) }, 0);
                assert_eq!(out.to_bits(), { let value: $ty = 1.0; value.to_bits() });
                // SAFETY: valid callback and output; null context and detail are accepted.
                assert_eq!(unsafe { $terminal(Some(core_stokes), null(), 0.5, 3.0, 1.0, 0.5, 18.0, 1.0, &raw mut out, null()) }, 0);
                assert_eq!(out.to_bits(), { let value: $ty = 1.0; value.to_bits() });
                // SAFETY: null outputs are accepted and rejected before any write.
                assert_eq!(unsafe { $scalar(9.0, null(), null()) }, 517);
                // SAFETY: null outputs are accepted and rejected before any write.
                assert_eq!(unsafe { $coefficient(0, 0.7, 0.5, null(), null()) }, 1029);
                // SAFETY: null outputs are accepted and rejected before any write.
                assert_eq!(unsafe { $velocity(0, 0.7, 0.5, 3.0, 1.0, 0.5, 18.0, null(), null()) }, 2053);
                // SAFETY: valid callback; null output is checked before invocation.
                assert_eq!(unsafe { $re(Some(stokes), null(), 9.0, 1.0, null(), null()) }, 1285);
                // SAFETY: valid callback; null output is checked before invocation.
                assert_eq!(unsafe { $terminal(Some(core_stokes), null(), 0.5, 3.0, 1.0, 0.5, 18.0, 1.0, null(), null()) }, 2309);
                // SAFETY: null drag and output are checked, drag first; detail is valid storage.
                assert_eq!(unsafe { $re(None, null(), 9.0, 1.0, null(), &raw mut detail) }, 261);
                check_detail(&detail, 261, "drag", "the pointer is null");
                // Given a non-null context, when either solver calls drag, then it receives that context unchanged.
                let mut coefficient: $ty = 24.0;
                let ctx = (&raw mut coefficient).cast::<core::ffi::c_void>();
                // SAFETY: context is a live coefficient; output and details are separate writable storage.
                assert_eq!(unsafe { $re(Some(contextual_stokes), ctx, 9.0, 1.0, &raw mut out, &raw mut detail) }, 0);
                assert_eq!(out.to_bits(), { let value: $ty = 0.5; value.to_bits() });
                check_detail(&detail, 0, "", "");
                // SAFETY: context and output remain valid and separate; null detail is accepted.
                assert_eq!(unsafe { $terminal(Some(contextual_stokes), ctx, 0.5, 3.0, 1.0, 0.5, 18.0, 1.0, &raw mut out, null()) }, 0);
                assert_eq!(out.to_bits(), { let value: $ty = 1.0; value.to_bits() });
                // Given null output, when called, then the callback is never invoked, even with invalid inputs.
                let mut calls = 0_u32;
                let ctx = (&raw mut calls).cast::<core::ffi::c_void>();
                // SAFETY: context is a live counter; null output is checked before invoking drag.
                assert_eq!(unsafe { $re(Some(counted_drag), ctx, -1.0, 1.0, null(), null()) }, 1285);
                // SAFETY: context remains valid; null output is checked before invoking drag.
                assert_eq!(unsafe { $terminal(Some(counted_drag), ctx, -0.5, 3.0, 1.0, 0.5, 18.0, 1.0, null(), null()) }, 2309);
                assert_eq!(calls, 0);
            }
        };
    }
    settling_checks!(settling_f64, f64, rm_fluidparticles_drag_coefficient, rm_fluidparticles_settling_velocity, rm_fluidparticles_terminal_reynolds_number, rm_fluidparticles_terminal_velocity, rm_fluidparticles_richardson_zaki_exponent, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds);
    settling_checks!(settling_f32, f32, rm_fluidparticles_drag_coefficient_f32, rm_fluidparticles_settling_velocity_f32, rm_fluidparticles_terminal_reynolds_number_f32, rm_fluidparticles_terminal_velocity_f32, rm_fluidparticles_richardson_zaki_exponent_f32, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32);

}
