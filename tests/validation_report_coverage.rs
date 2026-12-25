//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. The pages that give a number of functions are checked too.

use std::collections::BTreeSet;

/// Documented functions that are not in the report, each with the reason. A function with
/// reference rows does not belong here: it goes into `examples/validation_report.rs`.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "stokes_drag_coefficient_batch",
        "Rust batch wrapper: it repeats the scalar function, which is in the report",
    ),
    (
        "oseen_drag_coefficient_batch",
        "Rust batch wrapper: it repeats the scalar function, which is in the report",
    ),
    (
        "rouse_drag_coefficient_batch",
        "Rust batch wrapper: it repeats the scalar function, which is in the report",
    ),
    (
        "batch_kernel",
        "helper that applies a function to slices; it has no reference rows of its own",
    ),
];

fn report_functions() -> BTreeSet<String> {
    let text = include_str!("../docs/validation-report.json");
    text.lines()
        .filter_map(|line| line.strip_prefix("{\"function\": \""))
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_string)
        .collect()
}

fn documented_functions() -> Vec<String> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|line| line.strip_prefix("### `"))
        .filter_map(|rest| rest.strip_suffix('`'))
        .map(str::to_string)
        .collect()
}

/// Given the functions page, when each section is looked up, then it is in the report or in
/// `NOT_IN_REPORT`, and never in both.
#[test]
fn every_documented_function_is_in_the_report_or_listed_with_a_reason() {
    let report = report_functions();
    let listed: BTreeSet<_> = NOT_IN_REPORT.iter().map(|(name, _)| *name).collect();
    let documented = documented_functions();
    assert!(documented.len() > 40);
    for name in &documented {
        let in_report = report.contains(name);
        let is_listed = listed.contains(name.as_str());
        assert!(
            in_report || is_listed,
            "{name} is neither in the report nor in NOT_IN_REPORT"
        );
        assert!(
            !(in_report && is_listed),
            "{name} is in the report and in NOT_IN_REPORT"
        );
    }
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name}: no reason");
        assert!(
            documented.iter().any(|d| d == name),
            "{name}: not documented"
        );
    }
}

/// Given the report, when its lines are counted, then each function has one `f64` and one `f32` line.
#[test]
fn every_report_function_has_both_types() {
    let text = include_str!("../docs/validation-report.json");
    for name in report_functions() {
        for kind in ["f64", "f32"] {
            let prefix = format!("{{\"function\": \"{name}\", \"type\": \"{kind}\",");
            assert_eq!(text.matches(&prefix).count(), 1, "{name} {kind}");
        }
    }
}

/// Given the pages that name a number of functions of the report, when the number is read, then
/// it is the number of functions of the report.
#[test]
fn pages_give_the_true_number_of_report_functions() {
    let count = report_functions().len();
    let rows = include_str!("../docs/validation-report.json")
        .lines()
        .filter(|line| line.starts_with('{'))
        .count();
    assert_eq!(rows, 2 * count);
    let pages = [
        ("README.md", include_str!("../README.md")),
        ("docs/c-api.md", include_str!("../docs/c-api.md")),
        ("docs/excel.md", include_str!("../docs/excel.md")),
        ("docs/matlab.md", include_str!("../docs/matlab.md")),
        ("python/README.md", include_str!("../python/README.md")),
        ("wasm/js/README.md", include_str!("../wasm/js/README.md")),
    ];
    for (name, text) in pages {
        assert!(
            text.contains(&format!("{count} functions"))
                || text.contains(&format!("has {rows} rows")),
            "{name}: no true number of report functions"
        );
        assert!(!text.contains("has 72 rows"), "{name}: old row count");
        assert!(
            !text.contains("covers 36 functions") && !text.contains("compared with 4322"),
            "{name}: old count"
        );
    }
}
