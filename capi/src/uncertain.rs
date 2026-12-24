//! Uncertainty propagation for the C layer: thin wrappers over the core `_propagate` functions.
//! Status zero means success, with or without a note. A failure leaves every output unchanged.
//! The wrappers hold no state and add no formulas.

use crate::{Fault, RM_FLUIDPARTICLES_NULL_POINTER, RmFluidparticlesErrorDetail, fault_of};
use crate::{finish, position_code};
use core::ffi::c_char;
use ricemath_fluid_particles::Float;
use ricemath_fluid_particles::uncertain::{Measured, Propagated, Uncertain, UncertainError};

/// A standard deviation is negative, infinite or NaN.
pub const RM_FLUIDPARTICLES_BAD_STD_DEV: i32 = 8;
/// The correlation matrix is invalid.
pub const RM_FLUIDPARTICLES_BAD_CORRELATION: i32 = 9;
/// No finite, single-valued uncertainty exists for every output (a jump or an overflow).
pub const RM_FLUIDPARTICLES_UNAVAILABLE: i32 = 10;
/// Note kind: an input interval reaches a limit or a corner.
pub const RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (value and standard deviation are NaN).
pub const RM_FLUIDPARTICLES_NOTE_UNAVAILABLE: i32 = 2;

/// An output with its standard deviation and a note, in the layout of `rm_measured_out`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The nominal value.
    pub value: T,
    /// The propagated standard deviation.
    pub std_dev: T,
    /// Zero, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Returns the static text of a note code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidparticles_note_text(note: i32) -> *const c_char {
    match note & 255 {
        0 if note == 0 => c"",
        1 => c"near_limit: an input interval reaches a limit or a corner",
        2 => c"unavailable: no finite single-valued uncertainty",
        _ => c"unknown note",
    }
    .as_ptr()
}

fn fault_of_uncertain(e: &UncertainError, names: &[&str]) -> Fault {
    let at = |name: &str| names.iter().position(|n| *n == name);
    match e {
        UncertainError::Plain(plain) => fault_of(plain, names),
        UncertainError::BadStdDev { input } => Fault {
            code: position_code(RM_FLUIDPARTICLES_BAD_STD_DEV, at(input)),
            field: "std_dev",
            reason: "must be finite and not negative",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: position_code(RM_FLUIDPARTICLES_BAD_CORRELATION, Some(2)),
            field: "correlation",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: position_code(RM_FLUIDPARTICLES_UNAVAILABLE, at(u.reason)),
            field: "",
            reason: "no finite single-valued uncertainty",
        },
        _ => Fault {
            code: crate::RM_FLUIDPARTICLES_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

fn null_fault(position: usize, field: &'static str) -> Fault {
    Fault {
        code: position_code(RM_FLUIDPARTICLES_NULL_POINTER, Some(position)),
        field,
        reason: "the pointer is null",
    }
}

/// Reads, calls, then writes: nothing is written unless the whole call succeeds.
///
/// # Safety
/// Non-null pointers must be aligned and valid: `values` and `std_devs` for `N` reads,
/// `correlation` for `N * N` reads, `out` for one write and `gradient` for `N` writes.
unsafe fn propagate_call<T: Float, const N: usize>(
    ptrs: (*const T, *const T, *const T),
    out: *mut RmMeasuredOut<T>,
    gradient: *mut T,
    detail: *mut RmFluidparticlesErrorDetail,
    names: [&'static str; N],
    call: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>,
) -> i32 {
    let (values, std_devs, correlation) = ptrs;
    let result = (|| {
        if values.is_null() {
            return Err(null_fault(0, "values"));
        }
        if std_devs.is_null() {
            return Err(null_fault(1, "std_devs"));
        }
        if out.is_null() {
            return Err(null_fault(3, "out"));
        }
        let mut v = [T::ZERO; N];
        let mut s = [T::ZERO; N];
        // SAFETY: the caller guarantees `N` readable elements behind each non-null pointer.
        let vs = unsafe { core::slice::from_raw_parts(values, N) };
        // SAFETY: the caller guarantees `N` readable elements behind each non-null pointer.
        let ss = unsafe { core::slice::from_raw_parts(std_devs, N) };
        for ((d, x), (e, y)) in v.iter_mut().zip(vs).zip(s.iter_mut().zip(ss)) {
            *d = *x;
            *e = *y;
        }
        let matrix = if correlation.is_null() {
            None
        } else {
            let mut m = [[T::ZERO; N]; N];
            // SAFETY: the caller guarantees `N * N` readable elements.
            let cs = unsafe { core::slice::from_raw_parts(correlation, N * N) };
            for (row, chunk) in m.iter_mut().zip(cs.chunks(N)) {
                for (d, x) in row.iter_mut().zip(chunk) {
                    *d = *x;
                }
            }
            Some(m)
        };
        #[cfg(feature = "std")]
        let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call(v, s, matrix)))
            .map_err(|_| Fault {
                code: crate::RM_FLUIDPARTICLES_PANIC,
                field: "",
                reason: "the library had an internal error",
            })?;
        #[cfg(not(feature = "std"))]
        let r = call(v, s, matrix);
        r.map_err(|e| fault_of_uncertain(&e, &names))
    })();
    let result = result.map(|p| {
        let note = p.output.warning.map_or(0, |w| {
            let position = names.iter().position(|n| *n == w.input);
            position_code(RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT, position)
        });
        (p, note)
    });
    let status = match result {
        Ok((p, note)) => {
            // SAFETY: `out` is non-null, aligned, writable and exclusive by the caller's contract.
            unsafe {
                out.write(RmMeasuredOut {
                    value: p.output.value,
                    std_dev: p.output.std_dev,
                    note,
                });
            }
            if !gradient.is_null() {
                // SAFETY: the caller guarantees `N` writable elements behind a non-null pointer.
                let g = unsafe { core::slice::from_raw_parts_mut(gradient, N) };
                for (d, x) in g.iter_mut().zip(p.gradient) {
                    *d = x;
                }
            }
            Ok(())
        }
        Err(f) => Err(f),
    };
    // SAFETY: the caller guarantees `detail` is null or valid for one write.
    unsafe { finish(status, detail) }
}

/// A measured input in the layout of `rm_measured`: a nominal value and its standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation, finite and not negative.
    pub std_dev: T,
}

/// Checks one measured input; a bad standard deviation names the input.
fn measured_input<T: Float>(
    m: RmMeasured<T>,
    name: &'static str,
) -> Result<Measured<T>, UncertainError> {
    Measured::new(m.value, m.std_dev).map_err(|_| UncertainError::BadStdDev { input: name })
}

/// Calls the core function, then writes the output; a failure leaves `out` unchanged.
///
/// # Safety
/// A non-null `out` must be aligned, writable and exclusive for one write.
unsafe fn measured_call<T: Float>(
    out: *mut RmMeasuredOut<T>,
    names: &[&'static str],
    call: impl FnOnce() -> Result<Uncertain<T>, UncertainError>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null_fault(names.len(), "out"));
    }
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
        code: crate::RM_FLUIDPARTICLES_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let r = call();
    let u = r.map_err(|e| fault_of_uncertain(&e, names))?;
    let note = u.warning.map_or(0, |w| {
        position_code(
            RM_FLUIDPARTICLES_NOTE_NEAR_LIMIT,
            names.iter().position(|n| *n == w.input),
        )
    });
    // SAFETY: `out` is non-null, aligned, writable and exclusive by the caller's contract.
    unsafe {
        out.write(RmMeasuredOut {
            value: u.value,
            std_dev: u.std_dev,
            note,
        });
    }
    Ok(())
}

macro_rules! measured {
    ($doc:literal, $c64:ident, $c32:ident, $core:path, $($arg:ident),+) => {
        measured!(@one $doc, $c64, f64, $core, $($arg),+);
        measured!(@one $doc, $c32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// A non-null `out` must point to aligned, writable storage for one measured output,
        /// exclusively accessible for this call; null is an error. `detail` is null or valid
        /// for one write. Inspect `note` of a successful result: nonzero means a warning.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: RmMeasured<$ty>,)+ out: *mut RmMeasuredOut<$ty>, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
            let names = [$(stringify!($arg)),+];
            // SAFETY: the exported function's caller guarantees valid output storage.
            let result = unsafe {
                measured_call(out, &names, || $core($(measured_input($arg, stringify!($arg))?),+))
            };
            // SAFETY: the exported function's caller guarantees valid, separate detail storage.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! propagate {
    ($doc:literal, $c64:ident, $c32:ident, $core:path, $n:literal, $($arg:ident),+) => {
        propagate!(@one $doc, $c64, f64, $core, $n, $($arg),+);
        propagate!(@one $doc, $c32, f32, $core, $n, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $ty:ty, $core:path, $n:literal, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `values` and `std_devs` point to the inputs in order, `correlation` is null or a
        /// row-major matrix, `out` points to one output, `gradient` is null or has one entry per
        /// input, `detail` is null or one detail struct. Null `values`, `std_devs` or `out` is an error.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(values: *const $ty, std_devs: *const $ty, correlation: *const $ty, out: *mut RmMeasuredOut<$ty>, gradient: *mut $ty, detail: *mut RmFluidparticlesErrorDetail) -> i32 {
            // SAFETY: the exported function's caller guarantees valid storage.
            unsafe {
                propagate_call::<$ty, $n>((values, std_devs, correlation), out, gradient, detail, [$(stringify!($arg)),+], |v, s, c| $core(v, s, c))
            }
        }
    };
}

#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless particle Reynolds number.", rm_fluidparticles_particle_reynolds_number_propagate, rm_fluidparticles_particle_reynolds_number_propagate_f32, ricemath_fluid_particles::numbers::particle_reynolds_number_propagate, 4, velocity, diameter, rho_fluid, mu);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless packed bed Reynolds number.", rm_fluidparticles_packed_bed_reynolds_number_propagate, rm_fluidparticles_packed_bed_reynolds_number_propagate_f32, ricemath_fluid_particles::numbers::packed_bed_reynolds_number_propagate, 5, velocity, diameter, rho_fluid, mu, voidage);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Archimedes number.", rm_fluidparticles_archimedes_number_propagate, rm_fluidparticles_archimedes_number_propagate_f32, ricemath_fluid_particles::numbers::archimedes_number_propagate, 5, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Stokes drag coefficient.", rm_fluidparticles_stokes_drag_coefficient_propagate, rm_fluidparticles_stokes_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Oseen drag coefficient.", rm_fluidparticles_oseen_drag_coefficient_propagate, rm_fluidparticles_oseen_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_basic::oseen_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Schiller-Naumann drag coefficient.", rm_fluidparticles_schiller_naumann_drag_coefficient_propagate, rm_fluidparticles_schiller_naumann_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Clift-Gauvin drag coefficient.", rm_fluidparticles_clift_gauvin_drag_coefficient_propagate, rm_fluidparticles_clift_gauvin_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_curve::clift_gauvin_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Haider-Levenspiel drag coefficient.", rm_fluidparticles_haider_levenspiel_drag_coefficient_propagate, rm_fluidparticles_haider_levenspiel_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_curve::haider_levenspiel_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Morrison drag coefficient.", rm_fluidparticles_morrison_drag_coefficient_propagate, rm_fluidparticles_morrison_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_curve::morrison_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Almedeij dimensionless result (1).", rm_fluidparticles_almedeij_drag_coefficient_propagate, rm_fluidparticles_almedeij_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_curve::almedeij_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Ceylan dimensionless result (1).", rm_fluidparticles_ceylan_drag_coefficient_propagate, rm_fluidparticles_ceylan_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_curve::ceylan_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Cheng drag coefficient.", rm_fluidparticles_cheng_drag_coefficient_propagate, rm_fluidparticles_cheng_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_simple::cheng_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Khan-Richardson drag coefficient.", rm_fluidparticles_khan_richardson_drag_coefficient_propagate, rm_fluidparticles_khan_richardson_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Swamee-Ojha drag coefficient.", rm_fluidparticles_swamee_ojha_drag_coefficient_propagate, rm_fluidparticles_swamee_ojha_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Rouse drag coefficient.", rm_fluidparticles_rouse_drag_coefficient_propagate, rm_fluidparticles_rouse_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_simple::rouse_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Engelund hansen dimensionless result (1).", rm_fluidparticles_engelund_hansen_drag_coefficient_propagate, rm_fluidparticles_engelund_hansen_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_simple::engelund_hansen_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Graf dimensionless result (1).", rm_fluidparticles_graf_drag_coefficient_propagate, rm_fluidparticles_graf_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_simple::graf_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Mikhailov freire dimensionless result (1).", rm_fluidparticles_mikhailov_freire_drag_coefficient_propagate, rm_fluidparticles_mikhailov_freire_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_simple::mikhailov_freire_drag_coefficient_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Haider-Levenspiel shape drag coefficient.", rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_propagate, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient_propagate, 2, re, sphericity);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Ganser drag coefficient.", rm_fluidparticles_ganser_drag_coefficient_propagate, rm_fluidparticles_ganser_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_shape::ganser_drag_coefficient_propagate, 2, re, sphericity);
#[rustfmt::skip]
propagate!("Propagates uncertainty of ergun minimum fluidization reynolds (1).", rm_fluidparticles_ergun_minimum_fluidization_reynolds_propagate, rm_fluidparticles_ergun_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds_propagate, 3, ar, voidage, sphericity);
#[rustfmt::skip]
propagate!("Propagates uncertainty of wen yu minimum fluidization reynolds (1).", rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_propagate, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds_propagate, 1, ar);
#[rustfmt::skip]
propagate!("Propagates uncertainty of chitester minimum fluidization reynolds (1).", rm_fluidparticles_chitester_minimum_fluidization_reynolds_propagate, rm_fluidparticles_chitester_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds_propagate, 1, ar);
#[rustfmt::skip]
propagate!("Propagates uncertainty of grace minimum fluidization reynolds (1).", rm_fluidparticles_grace_minimum_fluidization_reynolds_propagate, rm_fluidparticles_grace_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds_propagate, 1, ar);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Wen yu voidage inertial dimensionless result (1).", rm_fluidparticles_wen_yu_voidage_inertial_propagate, rm_fluidparticles_wen_yu_voidage_inertial_propagate_f32, ricemath_fluid_particles::fluidization::wen_yu_voidage_inertial_propagate, 1, sphericity);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Wen yu voidage viscous dimensionless result (1).", rm_fluidparticles_wen_yu_voidage_viscous_propagate, rm_fluidparticles_wen_yu_voidage_viscous_propagate_f32, ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous_propagate, 1, sphericity);
#[rustfmt::skip]
propagate!("Propagates uncertainty of richardson zaki exponent (1).", rm_fluidparticles_richardson_zaki_exponent_propagate, rm_fluidparticles_richardson_zaki_exponent_propagate_f32, ricemath_fluid_particles::hindered::richardson_zaki_exponent_propagate, 2, re, wall_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of garside al dibouni exponent (1).", rm_fluidparticles_garside_al_dibouni_exponent_propagate, rm_fluidparticles_garside_al_dibouni_exponent_propagate_f32, ricemath_fluid_particles::hindered::garside_al_dibouni_exponent_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of rowe exponent (1).", rm_fluidparticles_rowe_exponent_propagate, rm_fluidparticles_rowe_exponent_propagate_f32, ricemath_fluid_particles::hindered::rowe_exponent_propagate, 1, re);
#[rustfmt::skip]
propagate!("Propagates uncertainty of hindered settling velocity (m/s).", rm_fluidparticles_hindered_settling_velocity_propagate, rm_fluidparticles_hindered_settling_velocity_propagate_f32, ricemath_fluid_particles::hindered::hindered_settling_velocity_propagate, 3, v_terminal, voidage, n);
#[rustfmt::skip]
propagate!("Propagates uncertainty of expanded bed voidage (1).", rm_fluidparticles_expanded_bed_voidage_propagate, rm_fluidparticles_expanded_bed_voidage_propagate_f32, ricemath_fluid_particles::hindered::expanded_bed_voidage_propagate, 3, velocity, v_terminal, n);
#[rustfmt::skip]
propagate!("Propagates uncertainty of ergun pressure gradient (Pa/m).", rm_fluidparticles_ergun_pressure_gradient_propagate, rm_fluidparticles_ergun_pressure_gradient_propagate_f32, ricemath_fluid_particles::packed_bed::ergun_pressure_gradient_propagate, 5, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
propagate!("Propagates uncertainty of kta pressure gradient (Pa/m).", rm_fluidparticles_kta_pressure_gradient_propagate, rm_fluidparticles_kta_pressure_gradient_propagate_f32, ricemath_fluid_particles::packed_bed::kta_pressure_gradient_propagate, 5, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
propagate!("Propagates uncertainty of kozeny carman pressure gradient (Pa/m).", rm_fluidparticles_kozeny_carman_pressure_gradient_propagate, rm_fluidparticles_kozeny_carman_pressure_gradient_propagate_f32, ricemath_fluid_particles::packed_bed::kozeny_carman_pressure_gradient_propagate, 5, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
propagate!("Propagates uncertainty of ergun superficial velocity (m/s).", rm_fluidparticles_ergun_superficial_velocity_propagate, rm_fluidparticles_ergun_superficial_velocity_propagate_f32, ricemath_fluid_particles::packed_bed::ergun_superficial_velocity_propagate, 5, diameter, voidage, gradient, rho_fluid, mu);
#[rustfmt::skip]
propagate!("Propagates uncertainty of stokes relaxation time (s).", rm_fluidparticles_stokes_relaxation_time_propagate, rm_fluidparticles_stokes_relaxation_time_propagate_f32, ricemath_fluid_particles::transient::stokes_relaxation_time_propagate, 3, diameter, rho_particle, mu);
#[rustfmt::skip]
propagate!("Propagates uncertainty of stokes transient velocity (m/s).", rm_fluidparticles_stokes_transient_velocity_propagate, rm_fluidparticles_stokes_transient_velocity_propagate_f32, ricemath_fluid_particles::transient::stokes_transient_velocity_propagate, 4, time, tau, v0, v_terminal);
#[rustfmt::skip]
propagate!("Propagates uncertainty of stokes transient distance (m).", rm_fluidparticles_stokes_transient_distance_propagate, rm_fluidparticles_stokes_transient_distance_propagate_f32, ricemath_fluid_particles::transient::stokes_transient_distance_propagate, 4, time, tau, v0, v_terminal);
#[rustfmt::skip]
propagate!("Propagates uncertainty of stokes terminal velocity (m/s).", rm_fluidparticles_stokes_terminal_velocity_propagate, rm_fluidparticles_stokes_terminal_velocity_propagate_f32, ricemath_fluid_particles::terminal::stokes_terminal_velocity_propagate, 5, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the pressure drop across a fluidized bed.", rm_fluidparticles_fluidized_bed_pressure_drop_propagate, rm_fluidparticles_fluidized_bed_pressure_drop_propagate_f32, ricemath_fluid_particles::fluidization::fluidized_bed_pressure_drop_propagate, 5, height, voidage, rho_particle, rho_fluid, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the bed height after expansion.", rm_fluidparticles_bed_height_at_voidage_propagate, rm_fluidparticles_bed_height_at_voidage_propagate_f32, ricemath_fluid_particles::fluidization::bed_height_at_voidage_propagate, 3, height0, voidage0, voidage);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Richardson dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_richardson_minimum_fluidization_reynolds_propagate, rm_fluidparticles_richardson_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds_propagate, 1, ar);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Saxena Vogel dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_propagate, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds_propagate, 1, ar);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Babu dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_babu_minimum_fluidization_reynolds_propagate, rm_fluidparticles_babu_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds_propagate, 1, ar);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Thonglimp dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_propagate, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_propagate_f32, ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds_propagate, 1, ar);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Francis wall factor (1).", rm_fluidparticles_francis_wall_factor_propagate, rm_fluidparticles_francis_wall_factor_propagate_f32, ricemath_fluid_particles::hindered::francis_wall_factor_propagate, 1, wall_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Haberman-Sayre wall factor (1).", rm_fluidparticles_haberman_sayre_wall_factor_propagate, rm_fluidparticles_haberman_sayre_wall_factor_propagate_f32, ricemath_fluid_particles::hindered::haberman_sayre_wall_factor_propagate, 1, wall_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Munroe wall factor (1).", rm_fluidparticles_munroe_wall_factor_propagate, rm_fluidparticles_munroe_wall_factor_propagate_f32, ricemath_fluid_particles::hindered::munroe_wall_factor_propagate, 1, wall_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Di Felice wall factor (1).", rm_fluidparticles_di_felice_wall_factor_propagate, rm_fluidparticles_di_felice_wall_factor_propagate_f32, ricemath_fluid_particles::hindered::di_felice_wall_factor_propagate, 2, re, wall_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless diameter (1).", rm_fluidparticles_dimensionless_diameter_propagate, rm_fluidparticles_dimensionless_diameter_propagate_f32, ricemath_fluid_particles::numbers::dimensionless_diameter_propagate, 5, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless velocity (1).", rm_fluidparticles_dimensionless_velocity_propagate, rm_fluidparticles_dimensionless_velocity_propagate_f32, ricemath_fluid_particles::numbers::dimensionless_velocity_propagate, 5, velocity, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Stokes number (1).", rm_fluidparticles_stokes_number_propagate, rm_fluidparticles_stokes_number_propagate_f32, ricemath_fluid_particles::numbers::stokes_number_propagate, 5, velocity, diameter, rho_particle, mu, length);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Ferguson-Church dimensionless velocity (1).", rm_fluidparticles_ferguson_church_dimensionless_velocity_propagate, rm_fluidparticles_ferguson_church_dimensionless_velocity_propagate_f32, ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity_propagate, 3, d_star, c1, c2);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Hadamard-Rybczynski factor (1).", rm_fluidparticles_hadamard_rybczynski_factor_propagate, rm_fluidparticles_hadamard_rybczynski_factor_propagate_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor_propagate, 1, viscosity_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Hadamard-Rybczynski drag coefficient (1).", rm_fluidparticles_hadamard_rybczynski_drag_coefficient_propagate, rm_fluidparticles_hadamard_rybczynski_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient_propagate, 2, re, viscosity_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Hadamard-Rybczynski terminal velocity (m/s).", rm_fluidparticles_hadamard_rybczynski_terminal_velocity_propagate, rm_fluidparticles_hadamard_rybczynski_terminal_velocity_propagate_f32, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity_propagate, 6, diameter, rho_particle, rho_fluid, mu, mu_particle, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Holzer-Sommerfeld drag coefficient (1).", rm_fluidparticles_holzer_sommerfeld_drag_coefficient_propagate, rm_fluidparticles_holzer_sommerfeld_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient_propagate, 3, re, sphericity, crosswise_sphericity);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Tran-Cong drag coefficient (1).", rm_fluidparticles_tran_cong_drag_coefficient_propagate, rm_fluidparticles_tran_cong_drag_coefficient_propagate_f32, ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient_propagate, 3, re, diameter_ratio, circularity);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the power-law particle Reynolds number.", rm_fluidparticles_power_law_particle_reynolds_number_propagate, rm_fluidparticles_power_law_particle_reynolds_number_propagate_f32, ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number_propagate, 5, velocity, diameter, rho_fluid, consistency, flow_index);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the power-law drag coefficient (AMU form).", rm_fluidparticles_power_law_drag_coefficient_amu_propagate, rm_fluidparticles_power_law_drag_coefficient_amu_propagate_f32, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu_propagate, 2, re, flow_index);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the power-law drag coefficient (KMY form).", rm_fluidparticles_power_law_drag_coefficient_kmy_propagate, rm_fluidparticles_power_law_drag_coefficient_kmy_propagate_f32, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy_propagate, 2, re, flow_index);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the power-law terminal velocity (AMU form).", rm_fluidparticles_power_law_terminal_velocity_amu_propagate, rm_fluidparticles_power_law_terminal_velocity_amu_propagate_f32, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu_propagate, 6, diameter, rho_particle, rho_fluid, consistency, flow_index, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the power-law terminal velocity (KMY form).", rm_fluidparticles_power_law_terminal_velocity_kmy_propagate, rm_fluidparticles_power_law_terminal_velocity_kmy_propagate_f32, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy_propagate, 6, diameter, rho_particle, rho_fluid, consistency, flow_index, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless gravity yield number.", rm_fluidparticles_gravity_yield_number_propagate, rm_fluidparticles_gravity_yield_number_propagate_f32, ricemath_fluid_particles::non_newtonian::gravity_yield_number_propagate, 5, yield_stress, diameter, rho_particle, rho_fluid, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Eotvos number.", rm_fluidparticles_eotvos_number_propagate, rm_fluidparticles_eotvos_number_propagate_f32, ricemath_fluid_particles::fluid_particle::eotvos_number_propagate, 5, diameter, rho_particle, rho_fluid, surface_tension, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the dimensionless Morton number.", rm_fluidparticles_morton_number_propagate, rm_fluidparticles_morton_number_propagate_f32, ricemath_fluid_particles::fluid_particle::morton_number_propagate, 5, rho_particle, rho_fluid, mu, surface_tension, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Mendelson bubble rise velocity.", rm_fluidparticles_mendelson_bubble_velocity_propagate, rm_fluidparticles_mendelson_bubble_velocity_propagate_f32, ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity_propagate, 4, diameter, rho_fluid, surface_tension, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Davies-Taylor bubble rise velocity.", rm_fluidparticles_davies_taylor_bubble_velocity_propagate, rm_fluidparticles_davies_taylor_bubble_velocity_propagate_f32, ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity_propagate, 2, curvature_radius, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Tomiyama bubble drag coefficient, clean liquid.", rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_propagate, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_propagate_f32, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean_propagate, 2, re, eotvos);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Tomiyama bubble drag coefficient, contaminated liquid.", rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_propagate, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_propagate_f32, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated_propagate, 2, re, eotvos);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Ishii-Zuber distorted-bubble drag coefficient.", rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_propagate, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_propagate_f32, ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber_propagate, 1, eotvos);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Grace terminal velocity of a bubble or drop.", rm_fluidparticles_grace_terminal_velocity_propagate, rm_fluidparticles_grace_terminal_velocity_propagate_f32, ricemath_fluid_particles::fluid_particle::grace_terminal_velocity_propagate, 6, diameter, rho_particle, rho_fluid, mu, surface_tension, g);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Jeschar random-bed voidage.", rm_fluidparticles_random_bed_voidage_jeschar_propagate, rm_fluidparticles_random_bed_voidage_jeschar_propagate_f32, ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar_propagate, 1, diameter_ratio);
#[rustfmt::skip]
propagate!("Propagates uncertainty of the Dixon random-bed voidage.", rm_fluidparticles_random_bed_voidage_dixon_propagate, rm_fluidparticles_random_bed_voidage_dixon_propagate_f32, ricemath_fluid_particles::random_bed::random_bed_voidage_dixon_propagate, 1, diameter_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless particle Reynolds number.", rm_fluidparticles_particle_reynolds_number_u, rm_fluidparticles_particle_reynolds_number_f32_u, ricemath_fluid_particles::numbers::particle_reynolds_number_u, velocity, diameter, rho_fluid, mu);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless packed bed Reynolds number.", rm_fluidparticles_packed_bed_reynolds_number_u, rm_fluidparticles_packed_bed_reynolds_number_f32_u, ricemath_fluid_particles::numbers::packed_bed_reynolds_number_u, velocity, diameter, rho_fluid, mu, voidage);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Archimedes number.", rm_fluidparticles_archimedes_number_u, rm_fluidparticles_archimedes_number_f32_u, ricemath_fluid_particles::numbers::archimedes_number_u, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Stokes drag coefficient.", rm_fluidparticles_stokes_drag_coefficient_u, rm_fluidparticles_stokes_drag_coefficient_f32_u, ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Oseen drag coefficient.", rm_fluidparticles_oseen_drag_coefficient_u, rm_fluidparticles_oseen_drag_coefficient_f32_u, ricemath_fluid_particles::drag_basic::oseen_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Schiller-Naumann drag coefficient.", rm_fluidparticles_schiller_naumann_drag_coefficient_u, rm_fluidparticles_schiller_naumann_drag_coefficient_f32_u, ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Clift-Gauvin drag coefficient.", rm_fluidparticles_clift_gauvin_drag_coefficient_u, rm_fluidparticles_clift_gauvin_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::clift_gauvin_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Haider-Levenspiel drag coefficient.", rm_fluidparticles_haider_levenspiel_drag_coefficient_u, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::haider_levenspiel_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Morrison drag coefficient.", rm_fluidparticles_morrison_drag_coefficient_u, rm_fluidparticles_morrison_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::morrison_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the Almedeij dimensionless result (1).", rm_fluidparticles_almedeij_drag_coefficient_u, rm_fluidparticles_almedeij_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::almedeij_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the Ceylan dimensionless result (1).", rm_fluidparticles_ceylan_drag_coefficient_u, rm_fluidparticles_ceylan_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::ceylan_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Cheng drag coefficient.", rm_fluidparticles_cheng_drag_coefficient_u, rm_fluidparticles_cheng_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::cheng_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Khan-Richardson drag coefficient.", rm_fluidparticles_khan_richardson_drag_coefficient_u, rm_fluidparticles_khan_richardson_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Swamee-Ojha drag coefficient.", rm_fluidparticles_swamee_ojha_drag_coefficient_u, rm_fluidparticles_swamee_ojha_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Rouse drag coefficient.", rm_fluidparticles_rouse_drag_coefficient_u, rm_fluidparticles_rouse_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::rouse_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the Engelund hansen dimensionless result (1).", rm_fluidparticles_engelund_hansen_drag_coefficient_u, rm_fluidparticles_engelund_hansen_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::engelund_hansen_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the Graf dimensionless result (1).", rm_fluidparticles_graf_drag_coefficient_u, rm_fluidparticles_graf_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::graf_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the Mikhailov freire dimensionless result (1).", rm_fluidparticles_mikhailov_freire_drag_coefficient_u, rm_fluidparticles_mikhailov_freire_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::mikhailov_freire_drag_coefficient_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Haider-Levenspiel shape drag coefficient.", rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_u, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient_u, re, sphericity);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Ganser drag coefficient.", rm_fluidparticles_ganser_drag_coefficient_u, rm_fluidparticles_ganser_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::ganser_drag_coefficient_u, re, sphericity);
#[rustfmt::skip]
measured!("Computes the measured form of ergun minimum fluidization reynolds (1).", rm_fluidparticles_ergun_minimum_fluidization_reynolds_u, rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds_u, ar, voidage, sphericity);
#[rustfmt::skip]
measured!("Computes the measured form of wen yu minimum fluidization reynolds (1).", rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_u, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds_u, ar);
#[rustfmt::skip]
measured!("Computes the measured form of chitester minimum fluidization reynolds (1).", rm_fluidparticles_chitester_minimum_fluidization_reynolds_u, rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds_u, ar);
#[rustfmt::skip]
measured!("Computes the measured form of grace minimum fluidization reynolds (1).", rm_fluidparticles_grace_minimum_fluidization_reynolds_u, rm_fluidparticles_grace_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds_u, ar);
#[rustfmt::skip]
measured!("Computes the measured form of the Wen yu voidage inertial dimensionless result (1).", rm_fluidparticles_wen_yu_voidage_inertial_u, rm_fluidparticles_wen_yu_voidage_inertial_f32_u, ricemath_fluid_particles::fluidization::wen_yu_voidage_inertial_u, sphericity);
#[rustfmt::skip]
measured!("Computes the measured form of the Wen yu voidage viscous dimensionless result (1).", rm_fluidparticles_wen_yu_voidage_viscous_u, rm_fluidparticles_wen_yu_voidage_viscous_f32_u, ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous_u, sphericity);
#[rustfmt::skip]
measured!("Computes the measured form of richardson zaki exponent (1).", rm_fluidparticles_richardson_zaki_exponent_u, rm_fluidparticles_richardson_zaki_exponent_f32_u, ricemath_fluid_particles::hindered::richardson_zaki_exponent_u, re, wall_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of garside al dibouni exponent (1).", rm_fluidparticles_garside_al_dibouni_exponent_u, rm_fluidparticles_garside_al_dibouni_exponent_f32_u, ricemath_fluid_particles::hindered::garside_al_dibouni_exponent_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of rowe exponent (1).", rm_fluidparticles_rowe_exponent_u, rm_fluidparticles_rowe_exponent_f32_u, ricemath_fluid_particles::hindered::rowe_exponent_u, re);
#[rustfmt::skip]
measured!("Computes the measured form of hindered settling velocity (m/s).", rm_fluidparticles_hindered_settling_velocity_u, rm_fluidparticles_hindered_settling_velocity_f32_u, ricemath_fluid_particles::hindered::hindered_settling_velocity_u, v_terminal, voidage, n);
#[rustfmt::skip]
measured!("Computes the measured form of expanded bed voidage (1).", rm_fluidparticles_expanded_bed_voidage_u, rm_fluidparticles_expanded_bed_voidage_f32_u, ricemath_fluid_particles::hindered::expanded_bed_voidage_u, velocity, v_terminal, n);
#[rustfmt::skip]
measured!("Computes the measured form of ergun pressure gradient (Pa/m).", rm_fluidparticles_ergun_pressure_gradient_u, rm_fluidparticles_ergun_pressure_gradient_f32_u, ricemath_fluid_particles::packed_bed::ergun_pressure_gradient_u, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
measured!("Computes the measured form of kta pressure gradient (Pa/m).", rm_fluidparticles_kta_pressure_gradient_u, rm_fluidparticles_kta_pressure_gradient_f32_u, ricemath_fluid_particles::packed_bed::kta_pressure_gradient_u, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
measured!("Computes the measured form of kozeny carman pressure gradient (Pa/m).", rm_fluidparticles_kozeny_carman_pressure_gradient_u, rm_fluidparticles_kozeny_carman_pressure_gradient_f32_u, ricemath_fluid_particles::packed_bed::kozeny_carman_pressure_gradient_u, diameter, voidage, velocity, rho_fluid, mu);
#[rustfmt::skip]
measured!("Computes the measured form of ergun superficial velocity (m/s).", rm_fluidparticles_ergun_superficial_velocity_u, rm_fluidparticles_ergun_superficial_velocity_f32_u, ricemath_fluid_particles::packed_bed::ergun_superficial_velocity_u, diameter, voidage, gradient, rho_fluid, mu);
#[rustfmt::skip]
measured!("Computes the measured form of stokes relaxation time (s).", rm_fluidparticles_stokes_relaxation_time_u, rm_fluidparticles_stokes_relaxation_time_f32_u, ricemath_fluid_particles::transient::stokes_relaxation_time_u, diameter, rho_particle, mu);
#[rustfmt::skip]
measured!("Computes the measured form of stokes transient velocity (m/s).", rm_fluidparticles_stokes_transient_velocity_u, rm_fluidparticles_stokes_transient_velocity_f32_u, ricemath_fluid_particles::transient::stokes_transient_velocity_u, time, tau, v0, v_terminal);
#[rustfmt::skip]
measured!("Computes the measured form of stokes transient distance (m).", rm_fluidparticles_stokes_transient_distance_u, rm_fluidparticles_stokes_transient_distance_f32_u, ricemath_fluid_particles::transient::stokes_transient_distance_u, time, tau, v0, v_terminal);
#[rustfmt::skip]
measured!("Computes the measured form of stokes terminal velocity (m/s).", rm_fluidparticles_stokes_terminal_velocity_u, rm_fluidparticles_stokes_terminal_velocity_f32_u, ricemath_fluid_particles::terminal::stokes_terminal_velocity_u, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
measured!("Computes the measured form of the pressure drop across a fluidized bed.", rm_fluidparticles_fluidized_bed_pressure_drop_u, rm_fluidparticles_fluidized_bed_pressure_drop_f32_u, ricemath_fluid_particles::fluidization::fluidized_bed_pressure_drop_u, height, voidage, rho_particle, rho_fluid, g);
#[rustfmt::skip]
measured!("Computes the measured form of the bed height after expansion.", rm_fluidparticles_bed_height_at_voidage_u, rm_fluidparticles_bed_height_at_voidage_f32_u, ricemath_fluid_particles::fluidization::bed_height_at_voidage_u, height0, voidage0, voidage);
#[rustfmt::skip]
measured!("Computes the measured form of the Richardson dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_richardson_minimum_fluidization_reynolds_u, rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds_u, ar);
#[rustfmt::skip]
measured!("Computes the measured form of the Saxena Vogel dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_u, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds_u, ar);
#[rustfmt::skip]
measured!("Computes the measured form of the Babu dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_babu_minimum_fluidization_reynolds_u, rm_fluidparticles_babu_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds_u, ar);
#[rustfmt::skip]
measured!("Computes the measured form of the Thonglimp dimensionless minimum fluidization Reynolds number.", rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_u, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds_u, ar);
#[rustfmt::skip]
measured!("Computes the measured form of the Francis wall factor (1).", rm_fluidparticles_francis_wall_factor_u, rm_fluidparticles_francis_wall_factor_f32_u, ricemath_fluid_particles::hindered::francis_wall_factor_u, wall_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the Haberman-Sayre wall factor (1).", rm_fluidparticles_haberman_sayre_wall_factor_u, rm_fluidparticles_haberman_sayre_wall_factor_f32_u, ricemath_fluid_particles::hindered::haberman_sayre_wall_factor_u, wall_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the Munroe wall factor (1).", rm_fluidparticles_munroe_wall_factor_u, rm_fluidparticles_munroe_wall_factor_f32_u, ricemath_fluid_particles::hindered::munroe_wall_factor_u, wall_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the Di Felice wall factor (1).", rm_fluidparticles_di_felice_wall_factor_u, rm_fluidparticles_di_felice_wall_factor_f32_u, ricemath_fluid_particles::hindered::di_felice_wall_factor_u, re, wall_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless diameter (1).", rm_fluidparticles_dimensionless_diameter_u, rm_fluidparticles_dimensionless_diameter_f32_u, ricemath_fluid_particles::numbers::dimensionless_diameter_u, diameter, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless velocity (1).", rm_fluidparticles_dimensionless_velocity_u, rm_fluidparticles_dimensionless_velocity_f32_u, ricemath_fluid_particles::numbers::dimensionless_velocity_u, velocity, rho_particle, rho_fluid, mu, g);
#[rustfmt::skip]
measured!("Computes the measured form of the Stokes number (1).", rm_fluidparticles_stokes_number_u, rm_fluidparticles_stokes_number_f32_u, ricemath_fluid_particles::numbers::stokes_number_u, velocity, diameter, rho_particle, mu, length);
#[rustfmt::skip]
measured!("Computes the measured form of the Ferguson-Church dimensionless velocity (1).", rm_fluidparticles_ferguson_church_dimensionless_velocity_u, rm_fluidparticles_ferguson_church_dimensionless_velocity_f32_u, ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity_u, d_star, c1, c2);
#[rustfmt::skip]
measured!("Computes the measured form of the Hadamard-Rybczynski factor (1).", rm_fluidparticles_hadamard_rybczynski_factor_u, rm_fluidparticles_hadamard_rybczynski_factor_f32_u, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor_u, viscosity_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the Hadamard-Rybczynski drag coefficient (1).", rm_fluidparticles_hadamard_rybczynski_drag_coefficient_u, rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient_u, re, viscosity_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the Hadamard-Rybczynski terminal velocity (m/s).", rm_fluidparticles_hadamard_rybczynski_terminal_velocity_u, rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32_u, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity_u, diameter, rho_particle, rho_fluid, mu, mu_particle, g);
#[rustfmt::skip]
measured!("Computes the measured form of the Holzer-Sommerfeld drag coefficient (1).", rm_fluidparticles_holzer_sommerfeld_drag_coefficient_u, rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient_u, re, sphericity, crosswise_sphericity);
#[rustfmt::skip]
measured!("Computes the measured form of the Tran-Cong drag coefficient (1).", rm_fluidparticles_tran_cong_drag_coefficient_u, rm_fluidparticles_tran_cong_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient_u, re, diameter_ratio, circularity);
#[rustfmt::skip]
measured!("Computes the measured form of the power-law particle Reynolds number.", rm_fluidparticles_power_law_particle_reynolds_number_u, rm_fluidparticles_power_law_particle_reynolds_number_f32_u, ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number_u, velocity, diameter, rho_fluid, consistency, flow_index);
#[rustfmt::skip]
measured!("Computes the measured form of the power-law drag coefficient (AMU form).", rm_fluidparticles_power_law_drag_coefficient_amu_u, rm_fluidparticles_power_law_drag_coefficient_amu_f32_u, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu_u, re, flow_index);
#[rustfmt::skip]
measured!("Computes the measured form of the power-law drag coefficient (KMY form).", rm_fluidparticles_power_law_drag_coefficient_kmy_u, rm_fluidparticles_power_law_drag_coefficient_kmy_f32_u, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy_u, re, flow_index);
#[rustfmt::skip]
measured!("Computes the measured form of the power-law terminal velocity (AMU form).", rm_fluidparticles_power_law_terminal_velocity_amu_u, rm_fluidparticles_power_law_terminal_velocity_amu_f32_u, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu_u, diameter, rho_particle, rho_fluid, consistency, flow_index, g);
#[rustfmt::skip]
measured!("Computes the measured form of the power-law terminal velocity (KMY form).", rm_fluidparticles_power_law_terminal_velocity_kmy_u, rm_fluidparticles_power_law_terminal_velocity_kmy_f32_u, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy_u, diameter, rho_particle, rho_fluid, consistency, flow_index, g);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless gravity yield number.", rm_fluidparticles_gravity_yield_number_u, rm_fluidparticles_gravity_yield_number_f32_u, ricemath_fluid_particles::non_newtonian::gravity_yield_number_u, yield_stress, diameter, rho_particle, rho_fluid, g);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Eotvos number.", rm_fluidparticles_eotvos_number_u, rm_fluidparticles_eotvos_number_f32_u, ricemath_fluid_particles::fluid_particle::eotvos_number_u, diameter, rho_particle, rho_fluid, surface_tension, g);
#[rustfmt::skip]
measured!("Computes the measured form of the dimensionless Morton number.", rm_fluidparticles_morton_number_u, rm_fluidparticles_morton_number_f32_u, ricemath_fluid_particles::fluid_particle::morton_number_u, rho_particle, rho_fluid, mu, surface_tension, g);
#[rustfmt::skip]
measured!("Computes the measured form of the Mendelson bubble rise velocity.", rm_fluidparticles_mendelson_bubble_velocity_u, rm_fluidparticles_mendelson_bubble_velocity_f32_u, ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity_u, diameter, rho_fluid, surface_tension, g);
#[rustfmt::skip]
measured!("Computes the measured form of the Davies-Taylor bubble rise velocity.", rm_fluidparticles_davies_taylor_bubble_velocity_u, rm_fluidparticles_davies_taylor_bubble_velocity_f32_u, ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity_u, curvature_radius, g);
#[rustfmt::skip]
measured!("Computes the measured form of the Tomiyama bubble drag coefficient, clean liquid.", rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_u, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32_u, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean_u, re, eotvos);
#[rustfmt::skip]
measured!("Computes the measured form of the Tomiyama bubble drag coefficient, contaminated liquid.", rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_u, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32_u, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated_u, re, eotvos);
#[rustfmt::skip]
measured!("Computes the measured form of the Ishii-Zuber distorted-bubble drag coefficient.", rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_u, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32_u, ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber_u, eotvos);
#[rustfmt::skip]
measured!("Computes the measured form of the Grace terminal velocity of a bubble or drop.", rm_fluidparticles_grace_terminal_velocity_u, rm_fluidparticles_grace_terminal_velocity_f32_u, ricemath_fluid_particles::fluid_particle::grace_terminal_velocity_u, diameter, rho_particle, rho_fluid, mu, surface_tension, g);
#[rustfmt::skip]
measured!("Computes the measured form of the Jeschar random-bed voidage.", rm_fluidparticles_random_bed_voidage_jeschar_u, rm_fluidparticles_random_bed_voidage_jeschar_f32_u, ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar_u, diameter_ratio);
#[rustfmt::skip]
measured!("Computes the measured form of the Dixon random-bed voidage.", rm_fluidparticles_random_bed_voidage_dixon_u, rm_fluidparticles_random_bed_voidage_dixon_f32_u, ricemath_fluid_particles::random_bed::random_bed_voidage_dixon_u, diameter_ratio);
