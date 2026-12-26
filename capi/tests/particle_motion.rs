//! Given the X34 reference rows, when the C exports run, then they match at the Rust test tolerance.
#![cfg(test)]

use core::ffi::c_void;
use ricemath_fluid_particles::Float;
use ricemath_fluid_particles_capi::{self as c, RmFluidparticlesErrorDetail as Detail};

const DATA: &str = include_str!("../../tests/data/x34.tsv");

fn blank() -> Detail {
    Detail {
        code: 0,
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

fn close(got: f64, want: f64, tolerance: f64, line: &str) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1e-12),
        "{line}: got {got}"
    );
}

macro_rules! suite {
    ($ty:ty, $module:ident, $basset:ident, $step:ident, $drag:path, $tol:expr, $path_tol:expr) => {
        mod $module {
            use super::*;

            unsafe extern "C" fn schiller(re: $ty, _ctx: *mut c_void) -> $ty {
                let mut out: $ty = 0.0;
                // SAFETY: `out` is valid and the detail is null.
                let status = unsafe { $drag(re, &mut out, core::ptr::null_mut()) };
                if status == 0 { out } else { <$ty>::NAN }
            }

            unsafe extern "C" fn nan_drag(_re: $ty, _ctx: *mut c_void) -> $ty {
                <$ty>::NAN
            }

            fn step(state: &[$ty; 4], v: &[$ty], dt: $ty, out: &mut [$ty; 4]) -> i32 {
                // SAFETY: all pointers are valid for the sizes the export documents.
                unsafe {
                    c::$step(
                        Some(schiller),
                        core::ptr::null_mut(),
                        state.as_ptr(),
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                        v[4],
                        v[5..7].as_ptr(),
                        dt,
                        out.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                }
            }

            #[test]
            fn replay() {
                let mut count = 0;
                for line in DATA.lines().filter(|l| !l.starts_with('#')) {
                    let mut fields = line.split('\t');
                    let name = fields.next().unwrap();
                    let raw: Vec<f64> = fields
                        .next()
                        .unwrap()
                        .split(',')
                        .map(|s| s.parse().unwrap())
                        .collect();
                    let want: Vec<f64> = fields.map(|s| s.parse().unwrap()).collect();
                    let a: Vec<$ty> = raw.iter().map(|v| <$ty as Float>::from_f64(*v)).collect();
                    if name == "basset" {
                        let mut out: $ty = -17.0;
                        // SAFETY: valid samples, output and null detail.
                        let status = unsafe {
                            c::$basset(
                                a[4..].as_ptr(),
                                a.len() - 4,
                                a[0],
                                a[1],
                                a[2],
                                a[3],
                                &mut out,
                                core::ptr::null_mut(),
                            )
                        };
                        assert_eq!(status, 0, "{line}");
                        close(Float::to_f64(out), want[0], $tol, line);
                        count += 1;
                    } else if name == "path" {
                        let steps = 2000_u32;
                        let dt = a[7] / <$ty as Float>::from_f64(f64::from(steps));
                        let mut state = [<$ty>::default(); 4];
                        for _ in 0..steps {
                            let mut next = [<$ty>::default(); 4];
                            assert_eq!(step(&state, &a, dt, &mut next), 0, "{line}");
                            state = next;
                        }
                        for (got, want) in state.iter().zip(&want) {
                            close(Float::to_f64(*got), *want, $path_tol, line);
                        }
                        count += 1;
                    }
                }
                assert!(count > 0);
            }

            #[test]
            fn invalid_input_gives_status_and_detail() {
                let samples: [$ty; 1] = [1.0];
                let mut out: $ty = -17.0;
                let mut detail = blank();
                // SAFETY: valid pointers.
                let status = unsafe {
                    c::$basset(
                        samples.as_ptr(),
                        1,
                        0.01,
                        0.001,
                        1000.0,
                        0.001,
                        &mut out,
                        &mut detail,
                    )
                };
                assert_eq!(status, 257);
                assert_eq!(out, -17.0);
                assert_eq!(detail.code, 257);
                assert!(
                    detail.field[..17]
                        .iter()
                        .map(|c| c.to_ne_bytes()[0])
                        .eq(b"relative_velocity".iter().copied())
                );
                // SAFETY: a null sample pointer is an error, not a read.
                let status = unsafe {
                    c::$basset(
                        core::ptr::null(),
                        2,
                        0.01,
                        0.001,
                        1000.0,
                        0.001,
                        &mut out,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, 5 + 256);
            }

            #[test]
            fn step_errors_do_not_cross_the_call() {
                let state = [<$ty>::default(); 4];
                let v: [$ty; 7] = [1e-4, 2650.0, 1000.0, 1e-3, 9.81, 0.0, 0.0];
                let mut out = [-17.0; 4];
                assert_eq!(step(&state, &v, 0.0, &mut out), 10 * 256 + 1);
                assert_eq!(out, [-17.0; 4]);
                // A drag callback that gives NaN is an error status, never a panic.
                let moving = [0.0, 0.0, 0.1, 0.0];
                // SAFETY: valid pointers and a callback that does not unwind.
                let status = unsafe {
                    c::$step(
                        Some(nan_drag),
                        core::ptr::null_mut(),
                        moving.as_ptr(),
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                        v[4],
                        v[5..7].as_ptr(),
                        1e-4,
                        out.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, 3);
                assert_eq!(out, [-17.0; 4]);
                // SAFETY: a null callback is checked before use.
                let status = unsafe {
                    c::$step(
                        None,
                        core::ptr::null_mut(),
                        state.as_ptr(),
                        v[0],
                        v[1],
                        v[2],
                        v[3],
                        v[4],
                        v[5..7].as_ptr(),
                        1e-4,
                        out.as_mut_ptr(),
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(status, 5 + 256);
            }
        }
    };
}

suite!(
    f64,
    double,
    rm_fluidparticles_basset_history_force,
    rm_fluidparticles_particle_trajectory_step,
    c::rm_fluidparticles_schiller_naumann_drag_coefficient,
    1e-13,
    1e-8
);
suite!(
    f32,
    single,
    rm_fluidparticles_basset_history_force_f32,
    rm_fluidparticles_particle_trajectory_step_f32,
    c::rm_fluidparticles_schiller_naumann_drag_coefficient_f32,
    3e-5,
    2e-3
);
