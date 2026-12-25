//! Writes the validation report (JSON) to the path that is the first argument: for each public
//! function and for `f64` and `f32`, the counts and the worst route O error of the replay.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod reference;

use std::collections::HashMap;
use std::io::{Error as IoError, ErrorKind, Write};

use ricemath_fluid_particles::drag_shape::{
    hadamard_rybczynski_drag_coefficient, hadamard_rybczynski_factor,
    hadamard_rybczynski_terminal_velocity,
};
use ricemath_fluid_particles::numbers::{
    dimensionless_diameter, dimensionless_velocity, ferguson_church_dimensionless_velocity,
    stokes_number,
};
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
fn entry<T: Float>(
    name: &str,
    f: impl Fn(&str, &[T]) -> Result<T, Error>,
) -> std::io::Result<String> {
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let r = replay::<T>(name, &f)?;
    #[cfg(test)]
    {
        let expected = reference::replay::<T, _>(name, f);
        assert_eq!(r.rows, expected.rows);
        assert_eq!(r.error_rows, expected.error_rows);
        assert_eq!(r.x_rows, expected.x_rows);
        assert_eq!(r.mono_steps, expected.mono_steps);
        assert_eq!(r.worst.to_bits(), expected.worst.to_bits());
    }
    Ok(format!(
        "{{\"function\": \"{name}\", \"type\": \"{kind}\", \"rows\": {}, \"error_rows\": {}, \"x_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    ))
}

/// The two lines (`f64`, then `f32`) of a function of `N` numeric arguments.
macro_rules! both {
    ($out:ident, $name:ident, $($a:ident),+) => {
        $out.push([
            entry::<f64>(stringify!($name), |_, v| {
                let [$($a),+] = first(v);
                $name($($a),+)
            })?,
            entry::<f32>(stringify!($name), |_, v| {
                let [$($a),+] = first(v);
                $name($($a),+)
            })?,
        ]);
    };
}

/// The lines of the modules `numbers` and the drag modules.
fn drag_entries(out: &mut Vec<[String; 2]>) -> std::io::Result<()> {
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
    Ok(())
}

/// The lines of the module `terminal` for one type.
fn terminal_entries<T: Float>() -> std::io::Result<[String; 3]> {
    Ok([
        entry::<T>("terminal_reynolds_number", |v, a| {
            let (drag, re_max) = seed_drag::<T>(v);
            let [x] = first(a);
            terminal_reynolds_number(x, re_max, drag)
        })?,
        entry::<T>("terminal_velocity", |v, a| {
            let (drag, re_max) = seed_drag::<T>(v);
            let [d, rp, rf, mu, g] = first(a);
            terminal_velocity(d, rp, rf, mu, g, re_max, drag)
        })?,
        entry::<T>("stokes_terminal_velocity", |_, a| {
            let [d, rp, rf, mu, g] = first(a);
            stokes_terminal_velocity(d, rp, rf, mu, g)
        })?,
    ])
}

/// The lines of the modules `transient` to `fluidization`.
fn bed_entries(out: &mut Vec<[String; 2]>) -> std::io::Result<()> {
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
    Ok(())
}

/// The lines of the module `law` for one type.
fn law_entries<T: Float>() -> std::io::Result<[String; 2]> {
    Ok([
        entry::<T>("drag_coefficient", |v, a| {
            let [re] = first(a);
            drag_coefficient(law::<T>(v), re)
        })?,
        entry::<T>("settling_velocity", |v, a| {
            let [d, rp, rf, mu, g] = first(a);
            settling_velocity(law::<T>(v), d, rp, rf, mu, g)
        })?,
    ])
}

/// One row of `tests/data/` (the plain tab layouts of `tests/fluid_sphere.rs` and
/// `tests/settling_numbers.rs`), normalised: the arguments, the error name, the route O value,
/// the factor `k`, the route X value and the scale of the bound of the test of the function.
struct PlainRow {
    args: Vec<f64>,
    error: String,
    o: f64,
    k: f64,
    x: f64,
    scale: f64,
}

fn num(s: &str) -> std::io::Result<f64> {
    s.parse()
        .map_err(|e| IoError::new(ErrorKind::InvalidData, format!("bad number {s:?}: {e}")))
}

/// The rows of `function` in `tests/data/<file>`; `None` for a row that does not call the library
/// (the fluid-sphere rows marked `X` compute the force formula in the test itself).
fn plain_rows(function: &str, file: &str) -> std::io::Result<Vec<PlainRow>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(file);
    let text = std::fs::read_to_string(path)?;
    let mut rows = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        if f.first() != Some(&function) {
            continue;
        }
        let bad = || IoError::new(ErrorKind::InvalidData, format!("bad row {line:?}"));
        let row = if file.starts_with("settling_numbers") {
            let [_, a, b, c, d, e, error, o, k, x] = f[..] else {
                return Err(bad());
            };
            let value = error == "-";
            let o = if value { num(o)? } else { 0.0 };
            PlainRow {
                args: [a, b, c, d, e]
                    .iter()
                    .map(|s| num(s))
                    .collect::<Result<_, _>>()?,
                error: match error {
                    "-" | "NoValue" => error.to_string(),
                    name => format!("InvalidInput:{name}"),
                },
                o,
                k: if value { num(k)? } else { 0.0 },
                x: if value { num(x)? } else { 0.0 },
                scale: o.abs(),
            }
        } else if function == "hadamard_rybczynski_terminal_velocity" {
            let [_, d, rp, rf, mu, mup, g, o, k, x] = f[..] else {
                return Err(bad());
            };
            let (oracle, particle_rho, fluid_rho) = (num(o)?, num(rp)?, num(rf)?);
            PlainRow {
                args: [d, rp, rf, mu, mup, g]
                    .iter()
                    .map(|s| num(s))
                    .collect::<Result<_, _>>()?,
                error: "-".into(),
                o: oracle,
                k: num(k)?,
                x: num(x).map(|_| f64::NAN)?,
                scale: oracle.abs()
                    + oracle.abs() * (particle_rho.abs() + fluid_rho.abs())
                        / (particle_rho - fluid_rho).abs(),
            }
        } else {
            let [_, a, b, route, error, o, k, x] = f[..] else {
                return Err(bad());
            };
            if route == "X" {
                continue;
            }
            let value = error == "-";
            let o = if value { num(o)? } else { 0.0 };
            PlainRow {
                args: vec![num(a).unwrap_or(0.0), num(b).unwrap_or(0.0)],
                error: error.to_string(),
                o,
                k: if value { num(k)? } else { 0.0 },
                x: if value { num(x)? } else { 0.0 },
                scale: o.abs(),
            }
        };
        rows.push(row);
    }
    Ok(rows)
}

/// The line of a function whose rows are in `tests/data/`: the same checks as its test
/// (`|y - o| <= k eps scale`, the named error rows, route X within 1e-5 of route O), and the worst
/// error in units of `eps * scale`.
fn plain_line<T: Float>(function: &str, file: &str) -> std::io::Result<String> {
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let call = |v: &[T]| -> Result<T, Error> {
        match (function, v) {
            ("hadamard_rybczynski_drag_coefficient", &[a, b, ..]) => {
                hadamard_rybczynski_drag_coefficient(a, b)
            }
            ("hadamard_rybczynski_factor", &[a, ..]) => hadamard_rybczynski_factor(a),
            ("hadamard_rybczynski_terminal_velocity", &[a, b, c, d, e, g, ..]) => {
                hadamard_rybczynski_terminal_velocity(a, b, c, d, e, g)
            }
            ("dimensionless_diameter", &[a, b, c, d, e, ..]) => {
                dimensionless_diameter(a, b, c, d, e)
            }
            ("dimensionless_velocity", &[a, b, c, d, e, ..]) => {
                dimensionless_velocity(a, b, c, d, e)
            }
            ("ferguson_church_dimensionless_velocity", &[a, b, c, ..]) => {
                ferguson_church_dimensionless_velocity(a, b, c)
            }
            ("stokes_number", &[a, b, c, d, e, ..]) => stokes_number(a, b, c, d, e),
            _ => Err(Error::InvalidInput {
                name: "row",
                reason: "no such function or too few arguments",
            }),
        }
    };
    let mut report = Report::default();
    let mut failures = Vec::new();
    let eps = T::EPSILON.to_f64();
    for row in plain_rows(function, file)? {
        report.rows += 1;
        let args: Vec<T> = row.args.iter().map(|v| T::from_f64(*v)).collect();
        let got = call(&args);
        let at = format!("{file} {function} args={:?}", row.args);
        if row.error != "-" {
            report.error_rows += 1;
            if !is_error(&row.error, &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", row.error));
            }
            continue;
        }
        let Ok(y) = got.map(Float::to_f64) else {
            failures.push(format!("{at}: expected a value, got an error"));
            continue;
        };
        let unit = eps * row.scale;
        report.worst = report.worst.max((y - row.o).abs() / unit);
        if (y - row.o).abs() > row.k * unit {
            failures.push(format!("{at}: got {y:e}, oracle {:e}", row.o));
        }
        if row.x.is_nan() {
            // The test of the function does not check the X column of its terminal rows.
            continue;
        }
        report.x_rows += 1;
        let x_limit = if file.starts_with("settling_numbers") {
            1e-6
        } else {
            1e-5
        };
        if (row.x - row.o).abs() > x_limit * row.o.abs() {
            failures.push(format!("{at}: route X {:e}", row.x));
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file}: failed rows:\n{}",
        failures.join("\n")
    );
    Ok(format!(
        "{{\"function\": \"{function}\", \"type\": \"{kind}\", \"rows\": {}, \"error_rows\": {}, \"x_rows\": {}, \"worst\": {:.3e}}}",
        report.rows, report.error_rows, report.x_rows, report.worst
    ))
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| IoError::new(ErrorKind::InvalidInput, "usage: validation_report <path>"))?;
    std::fs::write(path, report()?)
}

fn report() -> std::io::Result<String> {
    let mut out = Vec::new();
    drag_entries(&mut out)?;
    out.extend(
        terminal_entries::<f64>()?
            .into_iter()
            .zip(terminal_entries::<f32>()?)
            .map(<[String; 2]>::from),
    );
    bed_entries(&mut out)?;
    out.extend(
        law_entries::<f64>()?
            .into_iter()
            .zip(law_entries::<f32>()?)
            .map(<[String; 2]>::from),
    );
    for name in [
        "hadamard_rybczynski_drag_coefficient",
        "hadamard_rybczynski_factor",
        "hadamard_rybczynski_terminal_velocity",
    ] {
        out.push([
            plain_line::<f64>(name, "fluid_sphere.tsv")?,
            plain_line::<f32>(name, "fluid_sphere_f32.tsv")?,
        ]);
    }
    for name in [
        "dimensionless_diameter",
        "dimensionless_velocity",
        "ferguson_church_dimensionless_velocity",
        "stokes_number",
    ] {
        out.push([
            plain_line::<f64>(name, "settling_numbers.tsv")?,
            plain_line::<f32>(name, "settling_numbers_f32.tsv")?,
        ]);
    }
    let lines = out.concat().join(",\n");
    Ok(format!("[\n{lines}\n]\n"))
}

#[test]
fn report_covers_every_fixture_function_and_type() {
    let report = include_str!("../docs/validation-report.json");
    assert_eq!(
        report.lines().filter(|line| line.starts_with('{')).count(),
        72 + 14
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
    assert_eq!(report()?, include_str!("../docs/validation-report.json"));
    Ok(())
}

#[test]
fn given_malformed_rows_when_read_then_invalid_data_is_returned() {
    assert!(Row::read(&["function", "a1"], "stokes").is_err());
    let row = Row::read(&["function", "a1"], "stokes\tbad").unwrap();
    assert_eq!(
        row.field("missing").unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(row.number("a1").unwrap_err().kind(), ErrorKind::InvalidData);
}

/// The seed law used by terminal fixtures; unknown names fail before evaluation.
type DragFn<T> = fn(T) -> Result<T, Error>;

fn seed_drag<T: Float>(variant: &str) -> (DragFn<T>, T) {
    use ricemath_fluid_particles::drag_basic::{
        OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX,
    };
    match variant {
        "stokes" => (stokes_drag_coefficient::<T>, T::from_f64(STOKES_RE_MAX)),
        "oseen" => (oseen_drag_coefficient::<T>, T::from_f64(OSEEN_RE_MAX)),
        _ => {
            assert_eq!(
                variant, "schiller_naumann",
                "not a seed drag law: {variant}"
            );
            (
                schiller_naumann_drag_coefficient::<T>,
                T::from_f64(SCHILLER_NAUMANN_RE_MAX),
            )
        }
    }
}

/// A checked view of a fixture row, using the file's column names.
struct Row<'a> {
    columns: &'a [&'a str],
    fields: Vec<&'a str>,
}

impl<'a> Row<'a> {
    fn read(columns: &'a [&'a str], line: &'a str) -> std::io::Result<Self> {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != columns.len() {
            return Err(IoError::new(
                ErrorKind::InvalidData,
                format!("bad row {line:?}"),
            ));
        }
        Ok(Self { columns, fields })
    }

    fn field(&self, name: &str) -> std::io::Result<&str> {
        self.columns
            .iter()
            .position(|column| *column == name)
            .and_then(|index| self.fields.get(index).copied())
            .ok_or_else(|| IoError::new(ErrorKind::InvalidData, format!("no column {name}")))
    }

    fn number(&self, name: &str) -> std::io::Result<f64> {
        let field = self.field(name)?;
        field.parse().map_err(|error| {
            IoError::new(
                ErrorKind::InvalidData,
                format!("bad number {field:?}: {error}"),
            )
        })
    }

    fn args<T: Float>(&self) -> std::io::Result<Vec<T>> {
        let mut args = Vec::new();
        for column in ["a1", "a2", "a3", "a4", "a5"] {
            if self.field(column)? != "-" {
                args.push(T::from_f64(self.number(column)?));
            }
        }
        Ok(args)
    }
}

/// Replay counts and the worst route O error, with the same arithmetic as the test helper.
#[derive(Debug, Default)]
struct Report {
    rows: usize,
    error_rows: usize,
    x_rows: usize,
    mono_steps: usize,
    worst: f64,
}

/// Checks O, X and P without unchecked fixture indexing.
fn value_row<T: Float>(
    report: &mut Report,
    last: &mut HashMap<String, (f64, f64)>,
    failures: &mut Vec<String>,
    row: &Row<'_>,
    at: &str,
    y: f64,
) -> std::io::Result<()> {
    let o = row.number("o")?;
    let unit = T::EPSILON.to_f64() * row.number("scale")?;
    let bound = row.number("k")? * unit;
    if unit > 0.0 {
        report.worst = report.worst.max((y - o).abs() / unit);
    }
    if !within((y - o).abs(), bound) {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
            (y - o).abs()
        ));
    }
    if row.field("x")? != "-" {
        let x = row.number("x")?;
        report.x_rows += 1;
        if !within((y - x).abs(), bound + (x - o).abs()) {
            failures.push(format!("{at}: route X: got {y:e}, route X {x:e}"));
        }
    }
    let mono = row.field("mono")?;
    if mono == "up" || mono == "down" {
        let group = row
            .fields
            .get(3..7)
            .ok_or_else(|| IoError::new(ErrorKind::InvalidData, "missing monotonic group"))?
            .join(" ");
        let key = [row.field("variant")?, &group].join("|");
        if let Some(&(py, pb)) = last.get(&key) {
            report.mono_steps += 1;
            let step = if mono == "up" { py - y } else { y - py };
            if !within(step, 2.0 * bound.max(pb)) {
                failures.push(format!("{at}: route P: not {mono}: {py:e} then {y:e}"));
            }
        }
        last.insert(key, (y, bound));
    }
    Ok(())
}

fn is_error<T: Float>(error: &str, got: &Result<T, Error>) -> bool {
    if let Some(want) = error.strip_prefix("InvalidInput:") {
        matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want)
    } else if let Some(want) = error.strip_prefix("OutOfRange:") {
        matches!(got, Err(Error::OutOfRange { name, .. }) if *name == want)
    } else {
        error == "NoValue" && matches!(got, Err(Error::NoValue { .. }))
    }
}

fn replay<T: Float>(
    function: &str,
    f: impl Fn(&str, &[T]) -> Result<T, Error>,
) -> std::io::Result<Report> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let text = std::fs::read_to_string(path)?;
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines
        .next()
        .ok_or_else(|| IoError::new(ErrorKind::InvalidData, format!("{name}: no column line")))?
        .split('\t')
        .collect();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last = HashMap::new();
    for line in lines {
        let row = Row::read(&columns, line)?;
        if row.field("function")? != function {
            continue;
        }
        report.rows += 1;
        let args = row.args::<T>()?;
        let variant = row.field("variant")?;
        let at = format!(
            "{name} {function} variant={variant} args={:?}",
            args.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
        );
        let got = f(variant, &args);
        let error = row.field("error")?;
        if error != "-" {
            report.error_rows += 1;
            if !is_error(error, &got) {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        match got {
            Ok(y) => value_row::<T>(&mut report, &mut last, &mut failures, &row, &at, y.to_f64())?,
            Err(err) => failures.push(format!("{at}: expected a value, got the error {err:?}")),
        }
    }
    assert!(report.rows > 0, "{name}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    let _ = writeln!(std::io::stderr(), "{name} {function}: {report:?}");
    Ok(report)
}

fn within(error: f64, bound: f64) -> bool {
    error <= bound
}
