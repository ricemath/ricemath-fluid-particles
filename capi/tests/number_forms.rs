//! Given the number forms of the C library, when they run, then they match the plain functions.
#![cfg(test)]

use ricemath_fluid_particles_capi::{self as c, RmFluidparticlesErrorDetail as Detail, RmRatio};

const HEADER: &str = include_str!("../include/ricemath_fluidparticles.h");
const TABLE: &str = include_str!("../../docs/number-forms.tsv");
const LIB: &str = include_str!("../src/lib.rs");

fn ratio(num: i64, den: i64) -> RmRatio {
    RmRatio { num, den }
}

#[test]
fn every_listed_form_is_declared() {
    let mut missing = Vec::new();
    for line in LIB.lines().filter(|l| l.starts_with("scalar!(")) {
        let core = line.split(", ").nth(3).map_or("", |_| line);
        let plain = core
            .split("::")
            .last()
            .unwrap_or("")
            .split(',')
            .next()
            .unwrap_or("");
        let listed = TABLE.lines().any(|row| {
            let cells: Vec<&str> = row.split('\t').collect();
            cells.get(1) == Some(&plain) && matches!(cells.get(5), Some(&"exact" | &"rounded"))
        });
        assert!(listed, "{plain}: no row in docs/number-forms.tsv");
        for end in ["_ratio(", "_i64("] {
            let name = format!("{plain}{end}");
            if !HEADER.contains(&name) {
                missing.push(name);
            }
        }
    }
    assert!(missing.is_empty(), "missing forms: {missing:?}");
}

type Call<A, O> = unsafe extern "C" fn(A, *mut O, *mut Detail) -> i32;

fn call<A, O>(f: Call<A, O>, x: A, out: &mut O, detail: Option<&mut Detail>) -> i32 {
    let pointer = detail.map_or(core::ptr::null_mut(), core::ptr::from_mut);
    // SAFETY: `out` is a valid exclusive reference and `pointer` is null or a valid exclusive reference.
    unsafe { f(x, core::ptr::from_mut(out), pointer) }
}

#[test]
fn exact_form_gives_a_ratio() {
    let mut out = ratio(0, 1);
    let status = call(
        c::forms::rm_fluidparticles_stokes_drag_coefficient_ratio,
        ratio(1, 2),
        &mut out,
        None,
    );
    assert_eq!((status, out), (0, ratio(48, 1)));
    let status = call(
        c::forms::rm_fluidparticles_stokes_drag_coefficient_i64,
        1,
        &mut out,
        None,
    );
    assert_eq!((status, out), (0, ratio(24, 1)));
}

#[test]
fn rounded_form_matches_the_plain_function() {
    let (mut plain, mut form) = (0.0_f64, 0.0_f64);
    let a = call(
        c::rm_fluidparticles_schiller_naumann_drag_coefficient,
        100.0,
        &mut plain,
        None,
    );
    let b = call(
        c::forms::rm_fluidparticles_schiller_naumann_drag_coefficient_ratio,
        ratio(100, 1),
        &mut form,
        None,
    );
    assert_eq!((a, b), (0, 0));
    assert_eq!(plain, form);
    form = 0.0;
    let d = call(
        c::forms::rm_fluidparticles_schiller_naumann_drag_coefficient_i64,
        100,
        &mut form,
        None,
    );
    assert_eq!((d, plain), (0, form));
}

#[test]
fn two_to_the_53_plus_1_is_an_error() {
    let mut form = 0.0_f64;
    let big = (1_i64 << 53) + 1;
    let status = call(
        c::forms::rm_fluidparticles_schiller_naumann_drag_coefficient_i64,
        big,
        &mut form,
        None,
    );
    assert_eq!(
        c::rm_fluidparticles_error_kind(status),
        c::RM_FLUIDPARTICLES_INVALID_INPUT
    );
    assert_eq!(form, 0.0);
    // A ratio is rounded one time; the value is then above the range of the function.
    let status = call(
        c::forms::rm_fluidparticles_schiller_naumann_drag_coefficient_ratio,
        ratio(big, 1),
        &mut form,
        None,
    );
    assert_ne!(status, 0);
}

#[test]
fn denominator_zero_is_an_error() {
    let mut out = ratio(0, 1);
    let status = call(
        c::forms::rm_fluidparticles_stokes_drag_coefficient_ratio,
        ratio(1, 0),
        &mut out,
        None,
    );
    assert_eq!(
        c::rm_fluidparticles_error_kind(status),
        c::RM_FLUIDPARTICLES_INVALID_INPUT
    );
}

#[test]
fn result_that_does_not_fit_is_an_error() {
    let mut out = ratio(0, 1);
    let status = call(
        c::forms::rm_fluidparticles_stokes_drag_coefficient_ratio,
        ratio(1, i64::MAX),
        &mut out,
        None,
    );
    assert_ne!(status, 0);
    assert_eq!(out, ratio(0, 1));
}

#[test]
fn value_above_the_range_of_f32_is_an_error() {
    let mut out = 0.0_f32;
    let status = call(
        c::rm_fluidparticles_stokes_drag_coefficient_f32,
        1e-45,
        &mut out,
        None,
    );
    assert_eq!(
        c::rm_fluidparticles_error_kind(status),
        c::RM_FLUIDPARTICLES_NO_VALUE
    );
}
