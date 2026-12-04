//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

mod common;

use common::{Table, num, opt};
use ricemath_fluid_particles::Float;

const PLAN: [&str; 36] = [
    "archimedes_number",
    "cheng_drag_coefficient",
    "chitester_minimum_fluidization_reynolds",
    "clift_gauvin_drag_coefficient",
    "drag_coefficient",
    "ergun_minimum_fluidization_reynolds",
    "ergun_pressure_gradient",
    "ergun_superficial_velocity",
    "expanded_bed_voidage",
    "ganser_drag_coefficient",
    "garside_al_dibouni_exponent",
    "grace_minimum_fluidization_reynolds",
    "haider_levenspiel_drag_coefficient",
    "haider_levenspiel_shape_drag_coefficient",
    "hindered_settling_velocity",
    "khan_richardson_drag_coefficient",
    "kozeny_carman_pressure_gradient",
    "kta_pressure_gradient",
    "morrison_drag_coefficient",
    "oseen_drag_coefficient",
    "packed_bed_reynolds_number",
    "particle_reynolds_number",
    "richardson_zaki_exponent",
    "rouse_drag_coefficient",
    "rowe_exponent",
    "schiller_naumann_drag_coefficient",
    "settling_velocity",
    "stokes_drag_coefficient",
    "stokes_relaxation_time",
    "stokes_terminal_velocity",
    "stokes_transient_distance",
    "stokes_transient_velocity",
    "swamee_ojha_drag_coefficient",
    "terminal_reynolds_number",
    "terminal_velocity",
    "wen_yu_minimum_fluidization_reynolds",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

fn plan() -> Vec<String> {
    let mut v: Vec<String> = PLAN.iter().map(|s| (*s).to_string()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), plan(), "values.tsv");
    assert_eq!(names::<f32>(), plan(), "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue"
                        || r[e].starts_with("InvalidInput:")
                        || r[e].starts_with("OutOfRange:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// The rows of a function with a value (`value`) or with an error text (`error`) at the
/// first argument `a1` (relative match 1e-6).
fn has(t: &Table, function: &str, a1: f64, error: Option<&str>) -> bool {
    let (f, c1, e) = (t.col("function"), t.col("a1"), t.col("error"));
    t.rows.iter().any(|r| {
        r[f] == function
            && opt(&r[c1]).is_some_and(|z| (z - a1).abs() <= 1e-6 * a1.abs())
            && error.map_or(r[e] == "-", |want| r[e] == want)
    })
}

/// The hard cases of `PLAN.md` have rows in both files: a Reynolds number of 1e-38 (a value
/// in f64, `NoValue` in f32: `24 / Re` overflows), small Reynolds numbers for the forms that
/// overflow in f32, the small arguments of the forms that cancel, and the range errors.
#[test]
fn the_hard_cases_have_rows() {
    let t64 = Table::read::<f64>();
    let t32 = Table::read::<f32>();
    assert!(has(&t64, "stokes_drag_coefficient", 1e-38, None));
    assert!(has(&t32, "stokes_drag_coefficient", 1e-38, Some("NoValue")));
    for t in [&t64, &t32] {
        for function in ["morrison_drag_coefficient", "swamee_ojha_drag_coefficient"] {
            assert!(has(t, function, 1e-12, None), "{}: {function}", t.name);
        }
        assert!(has(t, "wen_yu_minimum_fluidization_reynolds", 1e-6, None));
        assert!(has(t, "ergun_minimum_fluidization_reynolds", 1e-6, None));
        assert!(has(t, "stokes_transient_distance", 1e-15, None));
        assert!(has(
            t,
            "schiller_naumann_drag_coefficient",
            2000.0,
            Some("OutOfRange:re")
        ));
        assert!(has(
            t,
            "terminal_reynolds_number",
            1e6,
            Some("OutOfRange:ar")
        ));
        let small_gradient = t.rows.iter().any(|r| {
            r[t.col("function")] == "ergun_superficial_velocity"
                && r[t.col("error")] == "-"
                && opt(&r[t.col("o")]).is_some_and(|v| v > 0.0 && v <= 1e-6)
        });
        assert!(small_gradient, "{}", t.name);
    }
}
