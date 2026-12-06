//! Writes the validation report (JSON) to the path that is the first argument: for each public
//! function and for `f64` and `f32`, the counts and the worst route O error of the replay.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod reference;

use std::io::{Error as IoError, ErrorKind};

use ricemath_fluid_particles::{
    DragLaw, Error, Float, archimedes_number, cheng_drag_coefficient,
    chitester_minimum_fluidization_reynolds, clift_gauvin_drag_coefficient, drag_coefficient,
    ergun_minimum_fluidization_reynolds, ergun_pressure_gradient, ergun_superficial_velocity,
    expanded_bed_voidage, ganser_drag_coefficient, garside_al_dibouni_exponent,
    grace_minimum_fluidization_reynolds, haider_levenspiel_drag_coefficient,
    haider_levenspiel_shape_drag_coefficient, hindered_settling_velocity,
    khan_richardson_drag_coefficient, kozeny_carman_pressure_gradient, kta_pressure_gradient,
    morrison_drag_coefficient, oseen_drag_coefficient, packed_bed_reynolds_number,
    particle_reynolds_number, richardson_zaki_exponent, rouse_drag_coefficient, rowe_exponent,
    schiller_naumann_drag_coefficient, settling_velocity, stokes_drag_coefficient,
    stokes_relaxation_time, stokes_terminal_velocity, stokes_transient_distance,
    stokes_transient_velocity, swamee_ojha_drag_coefficient, terminal_reynolds_number,
    terminal_velocity, wen_yu_minimum_fluidization_reynolds,
};

/// The first `N` arguments of a row. A missing one is NaN, so that its row fails.
fn first<T: Float, const N: usize>(a: &[T]) -> [T; N] {
    core::array::from_fn(|i| a.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN)))
}

/// The drag law of a `variant` field (the function of `tests/law.rs`).
fn law<T: Float>(variant: &str) -> DragLaw<T> {
    let (name, shape) = variant.split_once('/').unwrap_or((variant, "1"));
    let sphericity = T::from_f64(shape.parse::<f64>().unwrap_or(f64::NAN));
    match name {
        "stokes" => DragLaw::Stokes,
        "oseen" => DragLaw::Oseen,
        "schiller_naumann" => DragLaw::SchillerNaumann,
        "clift_gauvin" => DragLaw::CliftGauvin,
        "haider_levenspiel" => DragLaw::HaiderLevenspiel,
        "morrison" => DragLaw::Morrison,
        "cheng" => DragLaw::Cheng,
        "khan_richardson" => DragLaw::KhanRichardson,
        "swamee_ojha" => DragLaw::SwameeOjha,
        "rouse" => DragLaw::Rouse,
        "haider_levenspiel_shape" => DragLaw::HaiderLevenspielShape { sphericity },
        _ => {
            assert_eq!(name, "ganser", "unknown drag law: {variant}");
            DragLaw::Ganser { sphericity }
        }
    }
}

/// Replays one function and returns its line of the report.
fn entry<T: Float>(name: &str, f: impl Fn(&str, &[T]) -> Result<T, Error>) -> String {
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let r = reference::replay::<T, _>(name, f);
    format!(
        "{{\"function\": \"{name}\", \"type\": \"{kind}\", \"rows\": {}, \"error_rows\": {}, \"x_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
}

/// The two lines (`f64`, then `f32`) of a function of `N` numeric arguments.
macro_rules! both {
    ($out:ident, $name:ident, $($a:ident),+) => {
        $out.push([
            entry::<f64>(stringify!($name), |_, v| {
                let [$($a),+] = first(v);
                $name($($a),+)
            }),
            entry::<f32>(stringify!($name), |_, v| {
                let [$($a),+] = first(v);
                $name($($a),+)
            }),
        ]);
    };
}

/// The lines of the modules `numbers` and the drag modules.
fn drag_entries(out: &mut Vec<[String; 2]>) {
    both!(out, particle_reynolds_number, a, b, c, d);
    both!(out, packed_bed_reynolds_number, a, b, c, d, e);
    both!(out, archimedes_number, a, b, c, d, e);
    both!(out, stokes_drag_coefficient, a);
    both!(out, oseen_drag_coefficient, a);
    both!(out, schiller_naumann_drag_coefficient, a);
    both!(out, clift_gauvin_drag_coefficient, a);
    both!(out, haider_levenspiel_drag_coefficient, a);
    both!(out, morrison_drag_coefficient, a);
    both!(out, cheng_drag_coefficient, a);
    both!(out, khan_richardson_drag_coefficient, a);
    both!(out, swamee_ojha_drag_coefficient, a);
    both!(out, rouse_drag_coefficient, a);
    both!(out, haider_levenspiel_shape_drag_coefficient, a, b);
    both!(out, ganser_drag_coefficient, a, b);
}

/// The lines of the module `terminal` for one type.
fn terminal_entries<T: Float>() -> [String; 3] {
    [
        entry::<T>("terminal_reynolds_number", |v, a| {
            let (drag, re_max) = reference::seed_drag::<T>(v);
            let [x] = first(a);
            terminal_reynolds_number(x, re_max, drag)
        }),
        entry::<T>("terminal_velocity", |v, a| {
            let (drag, re_max) = reference::seed_drag::<T>(v);
            let [d, rp, rf, mu, g] = first(a);
            terminal_velocity(d, rp, rf, mu, g, re_max, drag)
        }),
        entry::<T>("stokes_terminal_velocity", |_, a| {
            let [d, rp, rf, mu, g] = first(a);
            stokes_terminal_velocity(d, rp, rf, mu, g)
        }),
    ]
}

/// The lines of the modules `transient` to `fluidization`.
fn bed_entries(out: &mut Vec<[String; 2]>) {
    both!(out, stokes_relaxation_time, a, b, c);
    both!(out, stokes_transient_velocity, a, b, c, d);
    both!(out, stokes_transient_distance, a, b, c, d);
    both!(out, richardson_zaki_exponent, a, b);
    both!(out, garside_al_dibouni_exponent, a);
    both!(out, rowe_exponent, a);
    both!(out, hindered_settling_velocity, a, b, c);
    both!(out, expanded_bed_voidage, a, b, c);
    both!(out, ergun_pressure_gradient, a, b, c, d, e);
    both!(out, kta_pressure_gradient, a, b, c, d, e);
    both!(out, kozeny_carman_pressure_gradient, a, b, c, d, e);
    both!(out, ergun_superficial_velocity, a, b, c, d, e);
    both!(out, ergun_minimum_fluidization_reynolds, a, b, c);
    both!(out, wen_yu_minimum_fluidization_reynolds, a);
    both!(out, chitester_minimum_fluidization_reynolds, a);
    both!(out, grace_minimum_fluidization_reynolds, a);
}

/// The lines of the module `law` for one type.
fn law_entries<T: Float>() -> [String; 2] {
    [
        entry::<T>("drag_coefficient", |v, a| {
            let [re] = first(a);
            drag_coefficient(law::<T>(v), re)
        }),
        entry::<T>("settling_velocity", |v, a| {
            let [d, rp, rf, mu, g] = first(a);
            settling_velocity(law::<T>(v), d, rp, rf, mu, g)
        }),
    ]
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| IoError::new(ErrorKind::InvalidInput, "usage: validation_report <path>"))?;
    // The helper of the route P tests has no use in the report: this call is its use here.
    assert!(reference::close(1.0_f64, 1.0, 0.0));
    let mut out = Vec::new();
    drag_entries(&mut out);
    out.extend(
        terminal_entries::<f64>()
            .into_iter()
            .zip(terminal_entries::<f32>())
            .map(<[String; 2]>::from),
    );
    bed_entries(&mut out);
    out.extend(
        law_entries::<f64>()
            .into_iter()
            .zip(law_entries::<f32>())
            .map(<[String; 2]>::from),
    );
    let lines = out.concat().join(",\n");
    std::fs::write(path, format!("[\n{lines}\n]\n"))
}

#[test]
fn report_covers_every_fixture_function_and_type() {
    let report = include_str!("../docs/validation-report.json");
    assert_eq!(
        report.lines().filter(|line| line.starts_with('{')).count(),
        72
    );
    for (kind, table) in [
        ("f64", reference::Table::read::<f64>()),
        ("f32", reference::Table::read::<f32>()),
    ] {
        let column = table.col("function");
        let functions: std::collections::BTreeSet<_> = table
            .rows
            .iter()
            .filter_map(|row| row.get(column))
            .collect();
        assert_eq!(functions.len(), 36);
        for name in functions {
            let prefix = format!("{{\"function\": \"{name}\", \"type\": \"{kind}\",");
            assert_eq!(report.matches(&prefix).count(), 1, "{name} {kind}");
        }
    }
}

#[test]
fn given_fixtures_when_replayed_then_report_matches_reference() -> std::io::Result<()> {
    let actual = replay::<f64>("stokes_drag_coefficient", |_, a| {
        let [re] = first(a);
        stokes_drag_coefficient(re)
    })?;
    let expected = reference::replay::<f64, _>("stokes_drag_coefficient", |_, a| {
        let [re] = first(a);
        stokes_drag_coefficient(re)
    });
    assert_eq!(actual, expected);
    Ok(())
}
