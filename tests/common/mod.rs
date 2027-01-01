//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, args|`: `variant` is the text of
//! the column `variant` (`-`, or the drag law of a terminal velocity row) and `args` holds
//! the numeric arguments `a1` .. `a5` of the row (those that are not `-`) in the order of the
//! signature. Examples: `|_, a| stokes_drag_coefficient(a[0])`,
//! `|_, a| ergun_pressure_gradient(a[0], a[1], a[2], a[3], a[4])`,
//! `|v, a| { let (drag, re_max) = common::seed_drag::<f64>(v); terminal_reynolds_number(a[0], re_max, drag) }`.
//!
//! Every helper is called by the test `helpers_are_used` at the end of this file, so no test
//! file gets a dead-code warning for the helpers that it does not call.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_fluid_particles::drag_basic::{
    OSEEN_RE_MAX, SCHILLER_NAUMANN_RE_MAX, STOKES_RE_MAX, oseen_drag_coefficient,
    schiller_naumann_drag_coefficient, stokes_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file("values.tsv")
        } else {
            Self::read_file("values_f32.tsv")
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        // Read at run time: a cached build of an earlier unpacked package must not hold an old path.
        let root = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
        let path: PathBuf = [root.as_str(), "tests", "fixtures", name].iter().collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The numeric arguments of a row, in the order of the signature: `a1` .. `a5` (each one
/// only when its field is not `-`), converted to `T` (exact: the f32 file holds f32 values).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    ["a1", "a2", "a3", "a4", "a5"]
        .iter()
        .filter_map(|c| opt(&r[t.col(c)]).map(T::from_f64))
        .collect()
}

/// A drag function of the crate.
pub(crate) type DragFn<T> = fn(T) -> Result<T, Error>;

/// The seed drag law that the column `variant` of a terminal velocity row names (`stokes`,
/// `oseen`, `schiller_naumann`), and the upper end of its range, for the `drag` and `re_max`
/// arguments of the functions of `terminal`.
pub(crate) fn seed_drag<T: Float>(variant: &str) -> (DragFn<T>, T) {
    match variant {
        "stokes" => (stokes_drag_coefficient::<T>, T::from_f64(STOKES_RE_MAX)),
        "oseen" => (oseen_drag_coefficient::<T>, T::from_f64(OSEEN_RE_MAX)),
        "schiller_naumann" => (
            schiller_naumann_drag_coefficient::<T>,
            T::from_f64(SCHILLER_NAUMANN_RE_MAX),
        ),
        other => panic!("not a seed drag law: {other}"),
    }
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue`, `InvalidInput` or `OutOfRange`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The steps of the monotonic check.
    pub(crate) mono_steps: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// True when `got` is the error that the column `error` names.
pub(crate) fn is_error<T: Float>(error: &str, got: &Result<T, Error>) -> bool {
    if let Some(want) = error.strip_prefix("InvalidInput:") {
        matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want)
    } else if let Some(want) = error.strip_prefix("OutOfRange:") {
        matches!(got, Err(Error::OutOfRange { name, .. }) if *name == want)
    } else {
        error == "NoValue" && matches!(got, Err(Error::NoValue { .. }))
    }
}

/// The state of one replay: the column indexes, the report, the failures, and the last value
/// and bound of each monotonic group.
struct Replay {
    report: Report,
    failures: Vec<String>,
    last: HashMap<String, (f64, f64)>,
}

impl Replay {
    /// Checks one value row: routes O, X and P.
    fn value_row<T: Float>(&mut self, t: &Table, r: &[String], at: &str, y: f64) {
        let o = num(&r[t.col("o")]);
        let unit = eps::<T>() * num(&r[t.col("scale")]);
        let bound = num(&r[t.col("k")]) * unit;
        if unit > 0.0 {
            self.report.worst = self.report.worst.max((y - o).abs() / unit);
        }
        if !within((y - o).abs(), bound) {
            self.failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                (y - o).abs()
            ));
        }
        if let Some(x) = opt(&r[t.col("x")]) {
            self.report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - o).abs()) {
                self.failures
                    .push(format!("{at}: route X: got {y:e}, route X {x:e}"));
            }
        }
        let mono = r[t.col("mono")].as_str();
        if mono == "up" || mono == "down" {
            let key = [r[t.col("variant")].as_str(), &r[3..7].join(" ")].join("|");
            if let Some(&(py, pb)) = self.last.get(&key) {
                self.report.mono_steps += 1;
                let step = if mono == "up" { py - y } else { y - py };
                if !within(step, 2.0 * bound.max(pb)) {
                    self.failures
                        .push(format!("{at}: route P: not {mono}: {py:e} then {y:e}"));
                }
            }
            self.last.insert(key, (y, bound));
        }
    }
}

/// Replays every row of `function` through `f(variant, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` and
///   `OutOfRange:<name>` must give that error with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up` or `down`): over the rows of one variant and the same
///   `a2` .. `a5` in the order of the file, no step against the direction larger than
///   `2 * k * eps * scale` (the larger bound of the two rows).
pub(crate) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cv, ce) = (t.col("function"), t.col("variant"), t.col("error"));
    let mut state = Replay {
        report: Report::default(),
        failures: Vec::new(),
        last: HashMap::new(),
    };
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        state.report.rows += 1;
        let a = args::<T>(&t, r);
        let at = format!(
            "{} {function} variant={} args={:?}",
            t.name,
            r[cv],
            a.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
        );
        let got = f(&r[cv], &a);
        let error = r[ce].as_str();
        if error != "-" {
            state.report.error_rows += 1;
            if !is_error(error, &got) {
                state
                    .failures
                    .push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        match got {
            Ok(y) => state.value_row::<T>(&t, r, &at, y.to_f64()),
            Err(err) => state
                .failures
                .push(format!("{at}: expected a value, got the error {err:?}")),
        }
    }
    assert!(state.report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &state.failures);
    eprintln!("{} {function}: {:?}", t.name, state.report);
    state.report
}

/// `|a - b| <= k * eps * |b|` in the type `T` (a helper for the route P tests).
pub(crate) fn close<T: Float>(a: T, b: T, k: f64) -> bool {
    within(
        (a.to_f64() - b.to_f64()).abs(),
        k * eps::<T>() * b.to_f64().abs(),
    )
}

/// Calls every helper once, so that a test file that uses only some of them has no
/// dead-code warning; and checks the small helpers.
#[test]
fn helpers_are_used() {
    replay_value(1.0, 1.0, 0.0, "exact helper probe");
    let mut count = 0;
    assert_eq!(replay_data("# comment\n\nrow\n", |_| count += 1), 1);
    assert_eq!(count, 1);
    assert!(within(1.0, 1.0) && !within(f64::NAN, 1.0));
    assert!(opt("-").is_none() && opt("0.5").is_some_and(|v| within((v - 0.5).abs(), 0.0)));
    assert!(close(1.0_f64, 1.0 + f64::EPSILON, 1.0));
    finish("none", &[]);
    let t = Table::read::<f32>();
    let row = &t.rows[0];
    assert_eq!(
        args::<f32>(&t, row).len(),
        row[2..7].iter().filter(|f| *f != "-").count()
    );
    let (drag, re_max) = seed_drag::<f64>("oseen");
    assert!(drag(re_max).is_ok() && drag(2.0 * re_max).is_err());
    assert!(is_error::<f64>(
        "NoValue",
        &Err(Error::NoValue { reason: "" })
    ));
    let r = replay::<f64, _>("stokes_drag_coefficient", |_, a| {
        stokes_drag_coefficient(a[0])
    });
    assert!(r.rows > r.error_rows && r.worst >= 0.0 && r.x_rows + r.mono_steps > 0);
    assert!(within(eps::<f32>(), 1.2e-7));
}

/// Shared O-bound replay for supplemental schemas. Adapters keep their column layouts,
/// error decoding and independent X/P checks; the caller supplies the unchanged absolute
/// bound from that schema (including its input-rounding scale).
pub(crate) fn replay_value(actual: f64, oracle: f64, bound: f64, line: &str) {
    assert!(
        within((actual - oracle).abs(), bound),
        "{line}: {actual:e}, O={oracle:e}, bound={bound:e}"
    );
}

/// Replay every non-comment supplemental row through its schema adapter, returning the
/// count. O bounds use `replay_value`; adapters retain the original X/P and error checks.
pub(crate) fn replay_data<'a>(data: &'a str, mut check: impl FnMut(&'a str)) -> usize {
    data.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .inspect(|line| check(line))
        .count()
}
