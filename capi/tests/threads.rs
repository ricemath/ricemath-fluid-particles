//! Concurrent fixture replay with per-call details and per-thread callback counters.
#![cfg(test)]
use core::ffi::c_void;
use ricemath_fluid_particles as core_api;
use ricemath_fluid_particles_capi::{self as c, RmFluidparticlesErrorDetail as Detail};

struct Row<'a> {
    function: &'a str,
    variant: &'a str,
    args: Vec<f64>,
    error: &'a str,
}

unsafe extern "C" fn drag(re: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: the caller supplies its exclusively borrowed, live counter for this call.
    let count = unsafe { &mut *ctx.cast::<usize>() };
    *count += 1;
    core_api::schiller_naumann_drag_coefficient(re).unwrap_or(f64::NAN)
}

fn invoke(row: &Row<'_>, counter: &mut usize, detail: &mut Detail) -> (i32, u64, usize) {
    *counter = 0;
    let mut out = -17.0_f64;
    let mut args = row.args.iter().copied();
    let mut next = || args.next().unwrap();
    let status = match row.function {
        // SAFETY: outputs are separate, aligned, exclusive live storage.
        "ergun_pressure_gradient" => unsafe {
            c::rm_fluidparticles_ergun_pressure_gradient(
                next(),
                next(),
                next(),
                next(),
                next(),
                &raw mut out,
                detail,
            )
        },
        "settling_velocity" => {
            let (name, shape) = row.variant.split_once('/').unwrap_or((row.variant, "0.7"));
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
            // SAFETY: outputs are separate, aligned, exclusive live storage.
            unsafe {
                c::rm_fluidparticles_settling_velocity(
                    i32::try_from(code).unwrap(),
                    shape.parse().unwrap(),
                    next(),
                    next(),
                    next(),
                    next(),
                    next(),
                    &raw mut out,
                    detail,
                )
            }
        }
        // SAFETY: the callback cannot unwind; ctx points to this thread's live counter,
        // separate from the aligned, exclusive output and detail storage.
        "terminal_velocity" => unsafe {
            c::rm_fluidparticles_terminal_velocity(
                Some(drag),
                core::ptr::from_mut(counter).cast(),
                next(),
                next(),
                next(),
                next(),
                next(),
                core_api::drag_basic::SCHILLER_NAUMANN_RE_MAX,
                &raw mut out,
                detail,
            )
        },
        other => panic!("unknown function {other}"),
    };
    assert!(args.next().is_none());
    (status, out.to_bits(), *counter)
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

// Given fixture successes and errors, when four threads replay them, then every result stays local.
#[test]
fn independent_calls() {
    let mut lines = include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|column| *column == name).unwrap();
    let rows: Vec<_> = lines
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            let function = fields[col("function")];
            if ![
                "settling_velocity",
                "terminal_velocity",
                "ergun_pressure_gradient",
            ]
            .contains(&function)
            {
                return None;
            }
            Some(Row {
                function,
                variant: fields[col("variant")],
                error: fields[col("error")],
                args: ["a1", "a2", "a3", "a4", "a5"]
                    .iter()
                    .map(|name| fields[col(name)])
                    .filter(|field| *field != "-")
                    .map(|field| field.parse().unwrap())
                    .collect(),
            })
        })
        .collect();
    for function in [
        "settling_velocity",
        "terminal_velocity",
        "ergun_pressure_gradient",
    ] {
        for kind in ["-", "InvalidInput"] {
            assert!(
                rows.iter()
                    .any(|r| r.function == function && r.error.starts_with(kind))
            );
        }
    }
    assert!(rows.iter().any(|r| r.error.starts_with("OutOfRange")));
    let mut counter = 0;
    let reference: Vec<_> = rows
        .iter()
        .map(|row| {
            let mut detail = dirty_detail();
            let result = invoke(row, &mut counter, &mut detail);
            (result, detail)
        })
        .collect();
    assert!(reference.iter().any(|((_, _, count), _)| *count > 0));
    assert!(
        reference
            .iter()
            .any(|((status, _, _), _)| c::rm_fluidparticles_error_kind(*status) == 1)
    );
    assert!(
        reference
            .iter()
            .any(|((status, _, _), _)| c::rm_fluidparticles_error_kind(*status) == 2)
    );
    std::thread::scope(|scope| {
        for start in 0..4 {
            let (rows, reference) = (&rows, &reference);
            scope.spawn(move || {
                let mut counter = 0;
                let mut detail = dirty_detail();
                for index in (0..rows.len()).cycle().skip(start).take(3 * rows.len()) {
                    let row = rows.get(index).unwrap();
                    let result = invoke(row, &mut counter, &mut detail);
                    let expected = reference.get(index).unwrap();
                    assert_eq!(
                        (result, detail),
                        *expected,
                        "{} {} {:?}",
                        row.function,
                        row.variant,
                        row.args
                    );
                    assert_eq!(
                        detail.expected_value.to_bits(),
                        expected.1.expected_value.to_bits()
                    );
                    assert_eq!(
                        detail.found_value.to_bits(),
                        expected.1.found_value.to_bits()
                    );
                }
            });
        }
    });
    println!(
        "threads: {} rows, {} C calls (one serial and twelve concurrent passes)",
        rows.len(),
        rows.len() * 13
    );
}
