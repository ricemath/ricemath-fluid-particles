//! Replay every fixture input through the C ABI and compare it with the Rust core.
#![cfg(test)]

use core::cell::Cell;
use core::ffi::c_void;
use ricemath_fluid_particles::{self as core_api, Error, Float};
use ricemath_fluid_particles_capi::{self as c, RmFluidparticlesErrorDetail as Detail};
use std::collections::BTreeSet;
use std::time::Instant;

type Drag<T> = fn(T) -> Result<T, Error>;
type Callback<T> = unsafe extern "C" fn(T, *mut c_void) -> T;

struct Row<'a> {
    function: &'a str,
    variant: &'a str,
    args: Vec<f64>,
    error: &'a str,
}

trait Replay: Float {
    fn bits(self) -> u64;
    fn independent(row: &Row<'_>, out: *mut Self, detail: *mut Detail) -> i32;
    fn checks(row: &Row<'_>) -> usize;
    fn dispatch(row: &Row<'_>) -> (bool, bool);
}

fn detail(code: i32) -> Detail {
    Detail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn dirty_detail() -> Detail {
    Detail {
        code: -17,
        set: 31,
        expected: 19,
        found: 23,
        index: 29,
        expected_value: 31.0,
        found_value: 37.0,
        field: [41; 32],
        reason: [43; 128],
    }
}

fn fixture_code(error: &str, names: &[&str]) -> i32 {
    let (kind, field) = error.split_once(':').unwrap_or((error, ""));
    let kind = match kind {
        "-" => 0,
        "InvalidInput" => 1,
        "OutOfRange" => 2,
        "NoValue" => 3,
        other => panic!("unknown fixture error {other}"),
    };
    let position = names.iter().position(|name| *name == field);
    kind + position.map_or(0, |i| 256 * i32::try_from(i + 1).unwrap())
}

fn compare<T: Replay>(
    row: &Row<'_>,
    expected: Result<T, Error>,
    names: &[&str],
    callback_error: bool,
    call: impl Fn(*mut T, *mut Detail) -> i32,
) -> (bool, bool) {
    let expected = if callback_error {
        Err(Error::NoValue {
            reason: "the drag callback gave a value that is not finite",
        })
    } else {
        expected
    };
    let marker = T::from_f64(-17.0);
    let mut out = marker;
    let mut actual_detail = dirty_detail();
    let status = call(&raw mut out, &raw mut actual_detail);
    let (want_status, want_bits, want_detail) = match expected {
        Ok(value) => (0, value.bits(), detail(0)),
        Err(e) => (
            c::error_code(&e, names),
            marker.bits(),
            c::fault_of(&e, names).detail(),
        ),
    };
    let mut matches = status == want_status
        && out.bits() == want_bits
        && actual_detail == want_detail
        && actual_detail.expected_value.to_bits() == want_detail.expected_value.to_bits()
        && actual_detail.found_value.to_bits() == want_detail.found_value.to_bits()
        && status == fixture_code(row.error, names);
    if expected.is_err() {
        out = marker;
        let null_status = call(&raw mut out, core::ptr::null_mut());
        matches &= null_status == want_status && out.bits() == marker.bits();
    }
    (matches, callback_error)
}

fn law<T: Float>(variant: &str) -> (i32, T) {
    let (name, shape) = variant.split_once('/').unwrap_or((variant, "nan"));
    let code = [
        "stokes",
        "oseen",
        "schiller_naumann",
        "clift_gauvin",
        "haider_levenspiel",
        "morrison",
        "cheng",
        "khan_richardson",
        "swamee_ojha",
        "rouse",
        "haider_levenspiel_shape",
        "ganser",
    ]
    .iter()
    .position(|candidate| *candidate == name)
    .unwrap();
    (
        i32::try_from(code).unwrap(),
        T::from_f64(shape.parse().unwrap()),
    )
}

macro_rules! callback {
    ($name:ident, $core:path) => {
        unsafe extern "C" fn $name<T: Float>(re: T, _ctx: *mut c_void) -> T {
            $core(re).unwrap_or(T::NAN)
        }
    };
}
callback!(stokes, core_api::stokes_drag_coefficient);
callback!(oseen, core_api::oseen_drag_coefficient);
callback!(
    schiller_naumann,
    core_api::schiller_naumann_drag_coefficient
);

fn seed<T: Float>(variant: &str) -> (Drag<T>, Callback<T>, T) {
    use core_api::drag_basic::{OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX};
    let (drag, callback, maximum): (Drag<T>, Callback<T>, f64) = match variant {
        "stokes" => (
            core_api::stokes_drag_coefficient,
            stokes::<T>,
            STOKES_RE_MAX,
        ),
        "oseen" => (core_api::oseen_drag_coefficient, oseen::<T>, OSEEN_RE_MAX),
        "schiller_naumann" => (
            core_api::schiller_naumann_drag_coefficient,
            schiller_naumann::<T>,
            SCHILLER_NAUMANN_RE_MAX,
        ),
        other => panic!("unknown seed law {other}"),
    };
    (drag, callback, T::from_f64(maximum))
}

macro_rules! invoke {
    (scalar, $ty:ty, $row:ident, $core:path, $c:ident, $($arg:ident),+) => {
        invoke!(@compare $row, $core($($arg),+), false, $c,
            [$(stringify!($arg),)+ "out"], [$($arg),+])
    };
    (law, $ty:ty, $row:ident, $core:path, $c:ident, $($arg:ident),+) => {{
        let (code, sphericity) = law::<$ty>($row.variant);
        let selected = c::law_of(code, sphericity).unwrap();
        invoke!(@compare $row, $core(selected, $($arg),+), false, $c,
            ["law", "sphericity", $(stringify!($arg),)+ "out"],
            [code, sphericity, $($arg),+])
    }};
    (callback, $ty:ty, $row:ident, $core:path, $c:ident, $($arg:ident),+) => {{
        let (drag, callback, re_max) = seed::<$ty>($row.variant);
        let failed = Cell::new(false);
        let expected = $core($($arg,)+ re_max, |re| {
            let result = drag(re);
            failed.set(failed.get() || result.is_err());
            result
        });
        invoke!(@compare $row, expected, failed.get(), $c,
            ["drag", "ctx", $(stringify!($arg),)+ "re_max", "out"],
            [Some(callback), core::ptr::null_mut(), $($arg,)+ re_max])
    }};
    (@compare $row:ident, $expected:expr, $failed:expr, $c:ident,
        [$($name:expr),+], [$($arg:expr),+]) => {
        compare($row, $expected, &[$($name),+], $failed, |out, detail| {
            // SAFETY: outputs are separate live, aligned storage or null; callbacks do not unwind.
            unsafe { c::$c($($arg,)+ out, detail) }
        })
    };
}

macro_rules! check_invoke {
    (scalar, $ty:ty, $row:ident, $core:path, $c:ident, $($arg:ident),+) => {
        check_invoke!(@run $row, [$(stringify!($arg),)+ "out"], [$($arg),+],
            |values, _code| { let mut it = values.iter().copied();
                $(let $arg = it.next().unwrap();)+ $core($($arg),+) },
            |values, _code, _null_drag, out, detail| {
                let mut it = values.iter().copied(); $(let $arg = it.next().unwrap();)+
                // SAFETY: output and detail are separate live storage or null.
                unsafe { c::$c($($arg,)+ out, detail) }
            })
    };
    (law, $ty:ty, $row:ident, $core:path, $c:ident, $($arg:ident),+) => {{
        let (code, _) = law::<$ty>($row.variant);
        check_invoke!(@run $row, ["law", "sphericity", $(stringify!($arg),)+ "out"],
            [<$ty>::from_f64(0.7), $($arg),+],
            |values, code| { let mut it = values.iter().copied();
                let selected = c::law_of(code, it.next().unwrap())?;
                $(let $arg = it.next().unwrap();)+ $core(selected, $($arg),+) },
            |values, code, _null_drag, out, detail| {
                let mut it = values.iter().copied(); let sphericity = it.next().unwrap();
                $(let $arg = it.next().unwrap();)+
                // SAFETY: output and detail are separate live storage or null.
                unsafe { c::$c(code, sphericity, $($arg,)+ out, detail) }
            }, code)
    }};
    (callback, $ty:ty, $row:ident, $core:path, $c:ident, $($arg:ident),+) => {{
        let (drag, callback, re_max) = seed::<$ty>($row.variant);
        check_invoke!(@run $row, ["drag", "ctx", $(stringify!($arg),)+ "re_max", "out"],
            [$($arg,)+ re_max],
            |values, _code| { let mut it = values.iter().copied();
                $(let $arg = it.next().unwrap();)+ $core($($arg,)+ it.next().unwrap(), drag) },
            |values, _code, null_drag, out, detail| {
                let mut it = values.iter().copied(); $(let $arg = it.next().unwrap();)+
                let re_max = it.next().unwrap();
                // SAFETY: callback ignores the accepted null ctx; outputs are live or null.
                unsafe { c::$c(if null_drag { None } else { Some(callback) },
                    core::ptr::null_mut(), $($arg,)+ re_max, out, detail) }
            })
    }};
    (@run $row:ident, $names:expr, $values:expr, $core:expr, $call:expr) => {
        check_invoke!(@run $row, $names, $values, $core, $call, 0)
    };
    (@run $row:ident, $names:expr, $values:expr, $core:expr, $call:expr, $code:expr) => {
        check_inputs($row.function, &$names, &mut $values, $code, $core, $call)
    };
}

fn verify_input<T: Replay>(
    function: &str,
    expected: Result<T, Detail>,
    call: impl Fn(*mut T, *mut Detail) -> i32,
) -> usize {
    let marker = T::from_f64(-17.0);
    for null_detail in [false, true] {
        let mut out = marker;
        let mut actual = dirty_detail();
        let pointer = if null_detail {
            core::ptr::null_mut()
        } else {
            &raw mut actual
        };
        let status = call(&raw mut out, pointer);
        let (want, bits, detail) = match expected {
            Ok(value) => (0, value.bits(), detail(0)),
            Err(detail) => (detail.code, marker.bits(), detail),
        };
        assert_eq!((status, out.bits()), (want, bits), "{function}");
        if !null_detail {
            assert_eq!(actual, detail, "{function}");
            assert_eq!(
                actual.expected_value.to_bits(),
                detail.expected_value.to_bits()
            );
            assert_eq!(actual.found_value.to_bits(), detail.found_value.to_bits());
        }
    }
    2
}

fn check_inputs<T: Replay>(
    function: &str,
    names: &[&str],
    values: &mut [T],
    code: i32,
    reference: impl Fn(&[T], i32) -> Result<T, Error>,
    call: impl Fn(&[T], i32, bool, *mut T, *mut Detail) -> i32,
) -> usize {
    let offset = names.len() - values.len() - 1;
    let mut calls = 0;
    let mut verify = |values: &[T], code, null_drag, null_out, expected| {
        calls += verify_input(function, expected, |out, detail| {
            let out = if null_out { core::ptr::null_mut() } else { out };
            call(values, code, null_drag, out, detail)
        });
    };
    for index in 0..values.len() {
        let saved = *values.get(index).unwrap();
        *values.get_mut(index).unwrap() = T::NAN;
        let expected = reference(values, code);
        match expected {
            Ok(value) => {
                assert_eq!(names.get(index + offset), Some(&"sphericity"), "{function}");
                assert!(code < 10, "{function}");
                *values.get_mut(index).unwrap() = saved;
                let baseline = reference(values, code).unwrap();
                assert_eq!(value.bits(), baseline.bits(), "{function}");
                *values.get_mut(index).unwrap() = T::NAN;
            }
            Err(e) => {
                let status = c::error_code(&e, names);
                let kind = c::rm_fluidparticles_error_kind(status);
                let position = i32::try_from(index + offset).unwrap();
                assert_eq!(kind, 1, "{function}: {e}");
                assert_eq!((status >> 8) - 1, position, "{function}: {e}");
            }
        }
        let expected = expected.map_err(|e| c::fault_of(&e, names).detail());
        verify(values, code, false, false, expected);
        *values.get_mut(index).unwrap() = saved;
    }
    let pointer_fault = |field, position| {
        let mut d = c::fault_of(
            &Error::InvalidInput {
                name: field,
                reason: "the pointer is null",
            },
            names,
        )
        .detail();
        d.code = 5 + 256 * position;
        d
    };
    let null_output = pointer_fault("out", i32::try_from(names.len()).unwrap());
    verify(values, code, false, true, Err(null_output));
    if names.first() == Some(&"drag") {
        verify(values, code, true, false, Err(pointer_fault("drag", 1)));
        let baseline = reference(values, code).unwrap();
        verify(values, code, false, false, Ok(baseline));
    }
    if names.first() == Some(&"law") {
        for invalid in [-1, 12] {
            let e = reference(values, invalid).unwrap_err();
            assert_eq!(c::error_code(&e, names), 257, "{function}");
            let expected = c::fault_of(&e, names).detail();
            verify(values, invalid, false, false, Err(expected));
        }
    }
    calls
}

macro_rules! oracle_invoke {
    (scalar, $ty:ty, $c:ident, $out:ident, $detail:ident, $($arg:ident),+) => {{
        // SAFETY: the replay owns separate aligned output and detail storage.
        unsafe { c::$c($($arg,)+ $out, $detail) }
    }};
    (law, $ty:ty, $c:ident, $out:ident, $detail:ident, $($arg:ident),+) => {{
        // SAFETY: the replay owns separate aligned output and detail storage.
        unsafe { c::$c(0, <$ty>::NAN, $($arg,)+ $out, $detail) }
    }};
    (callback, $ty:ty, $c:ident, $out:ident, $detail:ident, $($arg:ident),+) => {{
        unsafe extern "C" fn analytic_stokes(re: $ty, _: *mut c_void) -> $ty { 24.0 / re }
        // SAFETY: the callback does not unwind and ignores its null context; storage is live.
        unsafe { c::$c(Some(analytic_stokes), core::ptr::null_mut(), $($arg,)+ 1.0, $out, $detail) }
    }};
}

macro_rules! dispatch {
    ({$($original:tt)*} {$($mode:ident $name:ident, $core:path, $c64:ident, $c32:ident, ($($arg:ident),+);)+}) => {
        const ADDED_FUNCTIONS: &[&str] = &[$(stringify!($name)),+];
        dispatch!($($original)* $($mode $name, $core, $c64, $c32, ($($arg),+);)+);
    };
    ($($mode:ident $name:ident, $core:path, $c64:ident, $c32:ident, ($($arg:ident),+);)+) => {
        dispatch!(@one f64; $($mode $name, $core, $c64, ($($arg),+);)+);
        dispatch!(@one f32; $($mode $name, $core, $c32, ($($arg),+);)+);
        const FUNCTIONS: &[&str] = &[$(stringify!($name)),+];
    };
    (@one $ty:ty; $($mode:ident $name:ident, $core:path, $c:ident, ($($arg:ident),+);)+) => {
        impl Replay for $ty {
            fn bits(self) -> u64 { u64::from(self.to_bits()) }
            fn independent(row: &Row<'_>, out: *mut Self, detail: *mut Detail) -> i32 {
                let mut args = row.args.iter().copied().map(Self::from_f64);
                match row.function {
                    $(stringify!($name) => {
                        $(let $arg = args.next().unwrap();)+
                        oracle_invoke!($mode, $ty, $c, out, detail, $($arg),+)
                    })+
                    other => panic!("unknown function {other}"),
                }
            }
            fn checks(row: &Row<'_>) -> usize {
                let mut args = row.args.iter().copied().map(Self::from_f64);
                match row.function {
                    $(stringify!($name) => {
                        $(let $arg = args.next().unwrap();)+
                        check_invoke!($mode, $ty, row, $core, $c, $($arg),+)
                    })+
                    other => panic!("unknown function {other}"),
                }
            }
            fn dispatch(row: &Row<'_>) -> (bool, bool) {
                let mut args = row.args.iter().copied().map(Self::from_f64);
                match row.function {
                    $(stringify!($name) => {
                        $(let $arg = args.next().unwrap();)+
                        assert!(args.next().is_none(), "unexpected arguments");
                        invoke!($mode, $ty, row, $core, $c, $($arg),+)
                    })+
                    other => panic!("unknown function {other}"),
                }
            }
        }
    };
}

// The first group preserves the original order used by the WebAssembly metadata test.
#[rustfmt::skip]
dispatch! {
    {
    scalar particle_reynolds_number, core_api::numbers::particle_reynolds_number, rm_fluidparticles_particle_reynolds_number, rm_fluidparticles_particle_reynolds_number_f32, (velocity, diameter, rho_fluid, mu);
    scalar packed_bed_reynolds_number, core_api::numbers::packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number, rm_fluidparticles_packed_bed_reynolds_number_f32, (velocity, diameter, rho_fluid, mu, voidage);
    scalar archimedes_number, core_api::numbers::archimedes_number, rm_fluidparticles_archimedes_number, rm_fluidparticles_archimedes_number_f32, (diameter, rho_particle, rho_fluid, mu, g);
    scalar stokes_drag_coefficient, core_api::drag_basic::stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient, rm_fluidparticles_stokes_drag_coefficient_f32, (re);
    scalar oseen_drag_coefficient, core_api::drag_basic::oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient, rm_fluidparticles_oseen_drag_coefficient_f32, (re);
    scalar schiller_naumann_drag_coefficient, core_api::drag_basic::schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient, rm_fluidparticles_schiller_naumann_drag_coefficient_f32, (re);
    scalar clift_gauvin_drag_coefficient, core_api::drag_curve::clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient, rm_fluidparticles_clift_gauvin_drag_coefficient_f32, (re);
    scalar haider_levenspiel_drag_coefficient, core_api::drag_curve::haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32, (re);
    scalar morrison_drag_coefficient, core_api::drag_curve::morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient, rm_fluidparticles_morrison_drag_coefficient_f32, (re);
    scalar cheng_drag_coefficient, core_api::drag_simple::cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient, rm_fluidparticles_cheng_drag_coefficient_f32, (re);
    scalar khan_richardson_drag_coefficient, core_api::drag_simple::khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient, rm_fluidparticles_khan_richardson_drag_coefficient_f32, (re);
    scalar swamee_ojha_drag_coefficient, core_api::drag_simple::swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient, rm_fluidparticles_swamee_ojha_drag_coefficient_f32, (re);
    scalar rouse_drag_coefficient, core_api::drag_simple::rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient, rm_fluidparticles_rouse_drag_coefficient_f32, (re);
    scalar haider_levenspiel_shape_drag_coefficient, core_api::drag_shape::haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32, (re, sphericity);
    scalar ganser_drag_coefficient, core_api::drag_shape::ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient, rm_fluidparticles_ganser_drag_coefficient_f32, (re, sphericity);
    scalar ergun_minimum_fluidization_reynolds, core_api::fluidization::ergun_minimum_fluidization_reynolds, rm_fluidparticles_ergun_minimum_fluidization_reynolds, rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32, (ar, voidage, sphericity);
    scalar wen_yu_minimum_fluidization_reynolds, core_api::fluidization::wen_yu_minimum_fluidization_reynolds, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32, (ar);
    scalar chitester_minimum_fluidization_reynolds, core_api::fluidization::chitester_minimum_fluidization_reynolds, rm_fluidparticles_chitester_minimum_fluidization_reynolds, rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32, (ar);
    scalar grace_minimum_fluidization_reynolds, core_api::fluidization::grace_minimum_fluidization_reynolds, rm_fluidparticles_grace_minimum_fluidization_reynolds, rm_fluidparticles_grace_minimum_fluidization_reynolds_f32, (ar);
    scalar richardson_zaki_exponent, core_api::hindered::richardson_zaki_exponent, rm_fluidparticles_richardson_zaki_exponent, rm_fluidparticles_richardson_zaki_exponent_f32, (re, wall_ratio);
    scalar garside_al_dibouni_exponent, core_api::hindered::garside_al_dibouni_exponent, rm_fluidparticles_garside_al_dibouni_exponent, rm_fluidparticles_garside_al_dibouni_exponent_f32, (re);
    scalar rowe_exponent, core_api::hindered::rowe_exponent, rm_fluidparticles_rowe_exponent, rm_fluidparticles_rowe_exponent_f32, (re);
    scalar hindered_settling_velocity, core_api::hindered::hindered_settling_velocity, rm_fluidparticles_hindered_settling_velocity, rm_fluidparticles_hindered_settling_velocity_f32, (v_terminal, voidage, n);
    scalar expanded_bed_voidage, core_api::hindered::expanded_bed_voidage, rm_fluidparticles_expanded_bed_voidage, rm_fluidparticles_expanded_bed_voidage_f32, (velocity, v_terminal, n);
    scalar ergun_pressure_gradient, core_api::packed_bed::ergun_pressure_gradient, rm_fluidparticles_ergun_pressure_gradient, rm_fluidparticles_ergun_pressure_gradient_f32, (diameter, voidage, velocity, rho_fluid, mu);
    scalar kta_pressure_gradient, core_api::packed_bed::kta_pressure_gradient, rm_fluidparticles_kta_pressure_gradient, rm_fluidparticles_kta_pressure_gradient_f32, (diameter, voidage, velocity, rho_fluid, mu);
    scalar kozeny_carman_pressure_gradient, core_api::packed_bed::kozeny_carman_pressure_gradient, rm_fluidparticles_kozeny_carman_pressure_gradient, rm_fluidparticles_kozeny_carman_pressure_gradient_f32, (diameter, voidage, velocity, rho_fluid, mu);
    scalar ergun_superficial_velocity, core_api::packed_bed::ergun_superficial_velocity, rm_fluidparticles_ergun_superficial_velocity, rm_fluidparticles_ergun_superficial_velocity_f32, (diameter, voidage, gradient, rho_fluid, mu);
    scalar stokes_relaxation_time, core_api::transient::stokes_relaxation_time, rm_fluidparticles_stokes_relaxation_time, rm_fluidparticles_stokes_relaxation_time_f32, (diameter, rho_particle, mu);
    scalar stokes_transient_velocity, core_api::transient::stokes_transient_velocity, rm_fluidparticles_stokes_transient_velocity, rm_fluidparticles_stokes_transient_velocity_f32, (time, tau, v0, v_terminal);
    scalar stokes_transient_distance, core_api::transient::stokes_transient_distance, rm_fluidparticles_stokes_transient_distance, rm_fluidparticles_stokes_transient_distance_f32, (time, tau, v0, v_terminal);
    scalar stokes_terminal_velocity, core_api::terminal::stokes_terminal_velocity, rm_fluidparticles_stokes_terminal_velocity, rm_fluidparticles_stokes_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, g);
    law drag_coefficient, core_api::law::drag_coefficient, rm_fluidparticles_drag_coefficient, rm_fluidparticles_drag_coefficient_f32, (re);
    law settling_velocity, core_api::law::settling_velocity, rm_fluidparticles_settling_velocity, rm_fluidparticles_settling_velocity_f32, (diameter, rho_particle, rho_fluid, mu, g);
    callback terminal_reynolds_number, core_api::terminal::terminal_reynolds_number, rm_fluidparticles_terminal_reynolds_number, rm_fluidparticles_terminal_reynolds_number_f32, (ar);
    callback terminal_velocity, core_api::terminal::terminal_velocity, rm_fluidparticles_terminal_velocity, rm_fluidparticles_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, g);
    }
    {
    scalar almedeij_drag_coefficient, core_api::drag_curve::almedeij_drag_coefficient, rm_fluidparticles_almedeij_drag_coefficient, rm_fluidparticles_almedeij_drag_coefficient_f32, (re);
    scalar ceylan_drag_coefficient, core_api::drag_curve::ceylan_drag_coefficient, rm_fluidparticles_ceylan_drag_coefficient, rm_fluidparticles_ceylan_drag_coefficient_f32, (re);
    scalar engelund_hansen_drag_coefficient, core_api::drag_simple::engelund_hansen_drag_coefficient, rm_fluidparticles_engelund_hansen_drag_coefficient, rm_fluidparticles_engelund_hansen_drag_coefficient_f32, (re);
    scalar graf_drag_coefficient, core_api::drag_simple::graf_drag_coefficient, rm_fluidparticles_graf_drag_coefficient, rm_fluidparticles_graf_drag_coefficient_f32, (re);
    scalar mikhailov_freire_drag_coefficient, core_api::drag_simple::mikhailov_freire_drag_coefficient, rm_fluidparticles_mikhailov_freire_drag_coefficient, rm_fluidparticles_mikhailov_freire_drag_coefficient_f32, (re);
    scalar wen_yu_voidage_inertial, core_api::fluidization::wen_yu_voidage_inertial, rm_fluidparticles_wen_yu_voidage_inertial, rm_fluidparticles_wen_yu_voidage_inertial_f32, (sphericity);
    scalar wen_yu_voidage_viscous, core_api::fluidization::wen_yu_voidage_viscous, rm_fluidparticles_wen_yu_voidage_viscous, rm_fluidparticles_wen_yu_voidage_viscous_f32, (sphericity);
    scalar fluidized_bed_pressure_drop, core_api::fluidization::fluidized_bed_pressure_drop, rm_fluidparticles_fluidized_bed_pressure_drop, rm_fluidparticles_fluidized_bed_pressure_drop_f32, (height, voidage, rho_particle, rho_fluid, g);
    scalar bed_height_at_voidage, core_api::fluidization::bed_height_at_voidage, rm_fluidparticles_bed_height_at_voidage, rm_fluidparticles_bed_height_at_voidage_f32, (height0, voidage0, voidage);
    scalar richardson_minimum_fluidization_reynolds, core_api::fluidization::richardson_minimum_fluidization_reynolds, rm_fluidparticles_richardson_minimum_fluidization_reynolds, rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32, (ar);
    scalar saxena_vogel_minimum_fluidization_reynolds, core_api::fluidization::saxena_vogel_minimum_fluidization_reynolds, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32, (ar);
    scalar babu_minimum_fluidization_reynolds, core_api::fluidization::babu_minimum_fluidization_reynolds, rm_fluidparticles_babu_minimum_fluidization_reynolds, rm_fluidparticles_babu_minimum_fluidization_reynolds_f32, (ar);
    scalar thonglimp_minimum_fluidization_reynolds, core_api::fluidization::thonglimp_minimum_fluidization_reynolds, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32, (ar);
    scalar power_law_particle_reynolds_number, core_api::non_newtonian::power_law_particle_reynolds_number, rm_fluidparticles_power_law_particle_reynolds_number, rm_fluidparticles_power_law_particle_reynolds_number_f32, (velocity, diameter, rho_fluid, consistency, flow_index);
    scalar power_law_drag_coefficient_amu, core_api::non_newtonian::power_law_drag_coefficient_amu, rm_fluidparticles_power_law_drag_coefficient_amu, rm_fluidparticles_power_law_drag_coefficient_amu_f32, (re, flow_index);
    scalar power_law_drag_coefficient_kmy, core_api::non_newtonian::power_law_drag_coefficient_kmy, rm_fluidparticles_power_law_drag_coefficient_kmy, rm_fluidparticles_power_law_drag_coefficient_kmy_f32, (re, flow_index);
    scalar power_law_terminal_velocity_amu, core_api::non_newtonian::power_law_terminal_velocity_amu, rm_fluidparticles_power_law_terminal_velocity_amu, rm_fluidparticles_power_law_terminal_velocity_amu_f32, (diameter, rho_particle, rho_fluid, consistency, flow_index, g);
    scalar power_law_terminal_velocity_kmy, core_api::non_newtonian::power_law_terminal_velocity_kmy, rm_fluidparticles_power_law_terminal_velocity_kmy, rm_fluidparticles_power_law_terminal_velocity_kmy_f32, (diameter, rho_particle, rho_fluid, consistency, flow_index, g);
    scalar gravity_yield_number, core_api::non_newtonian::gravity_yield_number, rm_fluidparticles_gravity_yield_number, rm_fluidparticles_gravity_yield_number_f32, (yield_stress, diameter, rho_particle, rho_fluid, g);
    scalar eotvos_number, core_api::fluid_particle::eotvos_number, rm_fluidparticles_eotvos_number, rm_fluidparticles_eotvos_number_f32, (diameter, rho_particle, rho_fluid, surface_tension, g);
    scalar morton_number, core_api::fluid_particle::morton_number, rm_fluidparticles_morton_number, rm_fluidparticles_morton_number_f32, (rho_particle, rho_fluid, mu, surface_tension, g);
    scalar mendelson_bubble_velocity, core_api::fluid_particle::mendelson_bubble_velocity, rm_fluidparticles_mendelson_bubble_velocity, rm_fluidparticles_mendelson_bubble_velocity_f32, (diameter, rho_fluid, surface_tension, g);
    scalar davies_taylor_bubble_velocity, core_api::fluid_particle::davies_taylor_bubble_velocity, rm_fluidparticles_davies_taylor_bubble_velocity, rm_fluidparticles_davies_taylor_bubble_velocity_f32, (curvature_radius, g);
    scalar bubble_drag_coefficient_tomiyama_clean, core_api::fluid_particle::bubble_drag_coefficient_tomiyama_clean, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32, (re, eotvos);
    scalar bubble_drag_coefficient_tomiyama_contaminated, core_api::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32, (re, eotvos);
    scalar distorted_drag_coefficient_ishii_zuber, core_api::fluid_particle::distorted_drag_coefficient_ishii_zuber, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32, (eotvos);
    scalar grace_terminal_velocity, core_api::fluid_particle::grace_terminal_velocity, rm_fluidparticles_grace_terminal_velocity, rm_fluidparticles_grace_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, surface_tension, g);
    scalar random_bed_voidage_jeschar, core_api::random_bed::random_bed_voidage_jeschar, rm_fluidparticles_random_bed_voidage_jeschar, rm_fluidparticles_random_bed_voidage_jeschar_f32, (diameter_ratio);
    scalar random_bed_voidage_dixon, core_api::random_bed::random_bed_voidage_dixon, rm_fluidparticles_random_bed_voidage_dixon, rm_fluidparticles_random_bed_voidage_dixon_f32, (diameter_ratio);
    scalar francis_wall_factor, core_api::hindered::francis_wall_factor, rm_fluidparticles_francis_wall_factor, rm_fluidparticles_francis_wall_factor_f32, (wall_ratio);
    scalar haberman_sayre_wall_factor, core_api::hindered::haberman_sayre_wall_factor, rm_fluidparticles_haberman_sayre_wall_factor, rm_fluidparticles_haberman_sayre_wall_factor_f32, (wall_ratio);
    scalar munroe_wall_factor, core_api::hindered::munroe_wall_factor, rm_fluidparticles_munroe_wall_factor, rm_fluidparticles_munroe_wall_factor_f32, (wall_ratio);
    scalar di_felice_wall_factor, core_api::hindered::di_felice_wall_factor, rm_fluidparticles_di_felice_wall_factor, rm_fluidparticles_di_felice_wall_factor_f32, (re, wall_ratio);
    scalar dimensionless_diameter, core_api::numbers::dimensionless_diameter, rm_fluidparticles_dimensionless_diameter, rm_fluidparticles_dimensionless_diameter_f32, (diameter, rho_particle, rho_fluid, mu, g);
    scalar dimensionless_velocity, core_api::numbers::dimensionless_velocity, rm_fluidparticles_dimensionless_velocity, rm_fluidparticles_dimensionless_velocity_f32, (velocity, rho_particle, rho_fluid, mu, g);
    scalar stokes_number, core_api::numbers::stokes_number, rm_fluidparticles_stokes_number, rm_fluidparticles_stokes_number_f32, (velocity, diameter, rho_particle, mu, length);
    scalar ferguson_church_dimensionless_velocity, core_api::numbers::ferguson_church_dimensionless_velocity, rm_fluidparticles_ferguson_church_dimensionless_velocity, rm_fluidparticles_ferguson_church_dimensionless_velocity_f32, (d_star, c1, c2);
    scalar hadamard_rybczynski_factor, core_api::drag_shape::hadamard_rybczynski_factor, rm_fluidparticles_hadamard_rybczynski_factor, rm_fluidparticles_hadamard_rybczynski_factor_f32, (viscosity_ratio);
    scalar hadamard_rybczynski_drag_coefficient, core_api::drag_shape::hadamard_rybczynski_drag_coefficient, rm_fluidparticles_hadamard_rybczynski_drag_coefficient, rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32, (re, viscosity_ratio);
    scalar hadamard_rybczynski_terminal_velocity, core_api::drag_shape::hadamard_rybczynski_terminal_velocity, rm_fluidparticles_hadamard_rybczynski_terminal_velocity, rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32, (diameter, rho_particle, rho_fluid, mu, mu_particle, g);
    scalar holzer_sommerfeld_drag_coefficient, core_api::drag_shape::holzer_sommerfeld_drag_coefficient, rm_fluidparticles_holzer_sommerfeld_drag_coefficient, rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32, (re, sphericity, crosswise_sphericity);
    scalar tran_cong_drag_coefficient, core_api::drag_shape::tran_cong_drag_coefficient, rm_fluidparticles_tran_cong_drag_coefficient, rm_fluidparticles_tran_cong_drag_coefficient_f32, (re, diameter_ratio, circularity);
    }
}

fn replay<T: Replay>(file: &str, text: &str, counts: (usize, usize)) {
    let started = Instant::now();
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|column| *column == name).unwrap();
    let mut seen = BTreeSet::new();
    let mut failures = Vec::new();
    let (mut rows, mut errors, mut callback_errors) = (0, 0, 0);
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let row = Row {
            function: fields[col("function")],
            variant: fields[col("variant")],
            args: ["a1", "a2", "a3", "a4", "a5"]
                .iter()
                .map(|name| fields[col(name)])
                .filter(|field| *field != "-")
                .map(|field| field.parse::<f64>().unwrap())
                .collect(),
            error: fields[col("error")],
        };
        let (matches, callback_error) = T::dispatch(&row);
        if !matches {
            failures.push(format!(
                "{file}: {} {} {:?}",
                row.function, row.variant, row.args
            ));
        }
        rows += 1;
        errors += usize::from(row.error != "-");
        callback_errors += usize::from(callback_error);
        seen.insert(row.function);
    }
    println!(
        "{file}: {rows} replayed rows ({errors} error rows), {callback_errors} callback errors, {:?}",
        started.elapsed()
    );
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!((rows, errors), counts, "{file}");
    assert_eq!(callback_errors, 0, "{file}: errors from the law closure");
    assert_eq!(FUNCTIONS.len(), seen.len() + ADDED_FUNCTIONS.len());
    for function in FUNCTIONS
        .iter()
        .filter(|name| !ADDED_FUNCTIONS.contains(name))
    {
        assert!(seen.contains(function), "{file}: missing {function}");
    }
}

// Given every fixture row, when replayed through C, then core bits, status and details agree.
#[test]
fn replay_f64() {
    replay::<f64>(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
        (2162, 592),
    );
}

#[test]
fn replay_f32() {
    replay::<f32>(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        (2160, 604),
    );
}

// Given each first valid fixture row, when inputs are invalid, then C preserves core errors and output.
#[test]
fn input_checks() {
    fn run<T: Replay>(text: &str) -> usize {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|column| *column == name).unwrap();
        let mut seen = BTreeSet::new();
        let mut calls = 0;
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            let function = fields[col("function")];
            if fields[col("error")] != "-" || !seen.insert(function) {
                continue;
            }
            let row = Row {
                function,
                variant: fields[col("variant")],
                error: "-",
                args: ["a1", "a2", "a3", "a4", "a5"]
                    .iter()
                    .map(|name| fields[col(name)])
                    .filter(|field| *field != "-")
                    .map(|field| field.parse().unwrap())
                    .collect(),
            };
            calls += T::checks(&row);
        }
        assert_eq!(
            seen,
            FUNCTIONS
                .iter()
                .copied()
                .filter(|name| !ADDED_FUNCTIONS.contains(name))
                .collect()
        );
        calls
    }
    let started = Instant::now();
    let calls = run::<f64>(include_str!("../../tests/fixtures/values.tsv"))
        + run::<f32>(include_str!("../../tests/fixtures/values_f32.tsv"));
    println!("input_checks: {calls} C calls, {:?}", started.elapsed());
}

// Given supplemental fixtures, when exported rows are replayed, then both precisions preserve core bits and errors.
#[test]
#[rustfmt::skip]
fn replay_added_exports() {
    fn run<T: Replay>(texts: &[&str]) {
        let mut seen = BTreeSet::new();
        let (mut skipped, mut replayed) = (0, 0);
        for line in texts.iter().flat_map(|text| text.lines()).filter(|line| !line.starts_with('#')) {
            let mut fields = line.split('\t');
            let function = fields.next().unwrap();
            if !ADDED_FUNCTIONS.contains(&function) { skipped += 1; continue; }
            let bed = matches!(function, "fluidized_bed_pressure_drop" | "bed_height_at_voidage") || function.starts_with("wen_yu_voidage");
            let count = match function { "fluidized_bed_pressure_drop" => 5, "bed_height_at_voidage" => 3, _ => 1 };
            let args: Vec<f64> = fields.by_ref().take(count).map(|v| v.parse().unwrap()).collect();
            let error = if bed { "-" } else { fields.next().unwrap() };
            let error = if matches!(error, "InvalidInput" | "OutOfRange") { format!("{error}:re") } else { error.to_owned() };
            let row = Row { function, variant: "-", args, error: &error };
            assert!(T::dispatch(&row).0, "{function}: {:?}", row.args);
            if error == "-" && seen.insert(function) { T::checks(&row); }
            replayed += 1;
        }
        println!("supplemental fixtures: {replayed} replayed, {skipped} skipped");
        let fresh_only = [
            "francis_wall_factor", "haberman_sayre_wall_factor", "munroe_wall_factor",
            "di_felice_wall_factor", "dimensionless_diameter", "dimensionless_velocity",
            "stokes_number", "ferguson_church_dimensionless_velocity",
            "hadamard_rybczynski_factor", "hadamard_rybczynski_drag_coefficient",
            "hadamard_rybczynski_terminal_velocity", "holzer_sommerfeld_drag_coefficient",
            "tran_cong_drag_coefficient",
            // x34 rows: no supplemental f64/f32 fixture; fresh rows cross C in the next test.
            "power_law_particle_reynolds_number", "power_law_drag_coefficient_kmy",
            "power_law_drag_coefficient_amu", "power_law_terminal_velocity_kmy",
            "power_law_terminal_velocity_amu", "eotvos_number", "morton_number",
            "gravity_yield_number", "bubble_drag_coefficient_tomiyama_clean",
            "bubble_drag_coefficient_tomiyama_contaminated", "davies_taylor_bubble_velocity",
            "mendelson_bubble_velocity", "distorted_drag_coefficient_ishii_zuber",
            "grace_terminal_velocity", "random_bed_voidage_jeschar", "random_bed_voidage_dixon",
        ];
        assert_eq!(seen, ADDED_FUNCTIONS.iter().copied()
            .filter(|name| !fresh_only.contains(name)).collect());
    }
    macro_rules! precision {
        ($ty:ty, $suffix:literal) => {
            run::<$ty>(&[
                include_str!(concat!("../../tests/data/drag_more_curve", $suffix, ".tsv")),
                include_str!(concat!("../../tests/data/drag_more_simple", $suffix, ".tsv")),
                include_str!(concat!("../../tests/data/bed_voidage", $suffix, ".tsv")),
                include_str!(concat!("../../tests/data/fluidization_more", $suffix, ".tsv")),
            ]);
        };
    }
    precision!(f64, "");
    precision!(f32, "_f32");
}

// Given all declared scalar functions, when fresh O/X rows cross C, then independent bounds hold.
#[test]
fn independent_all_exports() {
    fn run<T: Replay>(precision: &str) {
        let mut seen = BTreeSet::new();
        for line in include_str!("../../tests/sverif/generated/fresh_points.tsv")
            .lines()
            .skip(2)
        {
            let cells: Vec<_> = line.split('\t').collect();
            if cells[0] != precision {
                continue;
            }
            let row = Row {
                function: cells[1],
                variant: "stokes",
                error: "-",
                args: cells[2..8]
                    .iter()
                    .filter(|v| **v != "-")
                    .map(|v| v.parse().unwrap())
                    .collect(),
            };
            let mut out = T::NAN;
            let mut actual = dirty_detail();
            assert_eq!(
                T::independent(&row, &raw mut out, &raw mut actual),
                0,
                "{line}"
            );
            assert_eq!(actual, detail(0));
            let oracle: f64 = cells[8].parse().unwrap();
            let bound = cells[9].parse::<f64>().unwrap()
                * cells[10].parse::<f64>().unwrap()
                * T::EPSILON.to_f64();
            assert!(
                (out.to_f64() - oracle).abs() <= bound,
                "{line}: {}",
                out.to_f64()
            );
            if seen.insert(row.function) {
                T::checks(&row);
            }
        }
        assert_eq!(seen.len(), 62);
    }
    run::<f64>("f64");
    run::<f32>("f32");
}

/// Native failures preserve details and output; success clears the same storage.
macro_rules! native_error_matrix {
    ($test:ident, $ty:ty, $stokes:ident) => {
        #[test]
        fn $test() {
            let mut out: $ty = 19.0;
            let mut actual = dirty_detail();
            for (input, kind, field, reason) in [
                (-1.0, 1, "re", "must be at least 0"),
                (
                    2.0,
                    2,
                    "re",
                    "above the upper end of the stated range of the correlation",
                ),
                (
                    <$ty>::MIN_POSITIVE * <$ty>::EPSILON,
                    3,
                    "",
                    "the result is not a finite value of the type",
                ),
            ] {
                // SAFETY: both pointers own aligned exclusive storage for the entire call.
                let status = unsafe { c::$stokes(input, &raw mut out, &raw mut actual) };
                let code = if field.is_empty() { kind } else { kind + 256 };
                assert_eq!(status, code);
                assert_eq!(c::rm_fluidparticles_error_kind(status), kind);
                let mut expected = detail(code);
                copy_detail_text(&mut expected.field, field);
                copy_detail_text(&mut expected.reason, reason);
                assert_eq!(actual, expected);
                assert_eq!(out, 19.0);
                // SAFETY: the same live storage may be reused; success clears every detail field.
                assert_eq!(unsafe { c::$stokes(0.5, &raw mut out, &raw mut actual) }, 0);
                assert_eq!(actual, detail(0));
                assert_eq!(out, 48.0);
                out = 19.0;
            }
            // SAFETY: null output is rejected before dereferencing it; detail is valid.
            let status = unsafe { c::$stokes(0.5, core::ptr::null_mut(), &raw mut actual) };
            assert_eq!(c::rm_fluidparticles_error_kind(status), 5);
            assert_eq!(actual.code, status);
        }
    };
}

native_error_matrix!(
    error_kind_matrix_and_clearing,
    f64,
    rm_fluidparticles_stokes_drag_coefficient
);
native_error_matrix!(
    error_kind_matrix_and_clearing_f32,
    f32,
    rm_fluidparticles_stokes_drag_coefficient_f32
);

/// Given every public kind, when named, then its stable ABI name is returned.
#[test]
fn error_kind_names() {
    use core::ffi::CStr;
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"out_of_range"),
        (3, c"no_value"),
        (4, c"no_convergence"),
        (5, c"null_pointer"),
        (6, c"panic"),
        (7, c"unknown_error"),
    ] {
        // SAFETY: every kind name is a static NUL-terminated C string.
        let actual = unsafe { CStr::from_ptr(c::rm_fluidparticles_error_kind_name(kind)) };
        assert_eq!(actual, name);
    }
}

fn copy_detail_text(target: &mut [core::ffi::c_char], source: &str) {
    for (target, byte) in target.iter_mut().zip(source.bytes()) {
        *target = core::ffi::c_char::try_from(byte).unwrap();
    }
}
