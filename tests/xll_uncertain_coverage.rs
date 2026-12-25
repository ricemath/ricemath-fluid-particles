//! Given the C header and `excel-xll/`, when the two are compared, then every function with an uncertainty
//! form has a `_U` worksheet function, and each function left out has a written reason.
//! Values, bits, correlation, seam and near-limit cases are run by `excel-xll/tests/harness.c` in the gate,
//! over the same rows of `tests/data/uncertain_reference.tsv` as the other languages.

use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

/// Names (C suffix, no `_f32`) that have a `_propagate` or `_u` form in the header.
fn header_names() -> BTreeSet<String> {
    let header = read("capi/include/ricemath_fluid_particles_uncertain.h");
    let mut names = BTreeSet::new();
    for line in header.lines() {
        let Some(rest) = line.split("rm_fluidparticles_").nth(1) else {
            continue;
        };
        let ident: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let base = ident.strip_suffix("_f32_u").map(str::to_owned).or_else(|| {
            ["_propagate_f32", "_propagate", "_u"]
                .iter()
                .find_map(|s| ident.strip_suffix(s).map(str::to_owned))
        });
        if let Some(base) = base {
            if line.starts_with("int32_t ") {
                names.insert(base);
            }
        }
    }
    names
}

/// Registered functions of the XLL list: (name, shape).
fn xll_functions() -> Vec<(String, String)> {
    read("excel-xll/src/udf_list.h")
        .lines()
        .filter_map(|line| {
            let inner = line.strip_prefix("UDF(")?;
            let mut parts = inner.split(", ");
            let name = parts.next()?.to_owned();
            let _id = parts.next()?;
            Some((name, parts.next()?.to_owned()))
        })
        .collect()
}

/// Excluded from the `_U` forms, with the reason. The shape has no uncertain form because the first input
/// is an integer law code (see `excel-xll/src/udf_u.h`), and the header has no uncertainty form for it.
const EXCLUDED: [(&str, &str); 3] = [
    (
        "drag_coefficient",
        "the first input is an integer law code; the header has no uncertainty form",
    ),
    (
        "settling_velocity",
        "the first input is an integer law code; the header has no uncertainty form",
    ),
    (
        "terminal_reynolds_number",
        "the first input is an integer law code; the header has no uncertainty form",
    ),
];

#[test]
fn no_function_is_missing() {
    let functions = xll_functions();
    let header = header_names();
    assert!(header.len() >= 70, "header list read: {}", header.len());
    for name in &header {
        let found = functions.iter().find(|(n, _)| n == name);
        let (_, shape) =
            found.unwrap_or_else(|| panic!("{name} has an uncertainty form but no XLL entry"));
        assert!(
            !shape.starts_with("LAW"),
            "{name} has a law shape, so no _U form"
        );
    }
}

#[test]
fn exclusions_have_reasons() {
    let header = header_names();
    let functions = xll_functions();
    for (name, shape) in &functions {
        if header.contains(name) {
            continue;
        }
        let reason = EXCLUDED.iter().find(|(n, _)| n == name).map(|(_, r)| *r);
        let reason = reason.unwrap_or_else(|| panic!("{name} has no _U form and no reason"));
        assert!(
            shape.starts_with("LAW"),
            "{name} is excluded but is not a law shape"
        );
        assert!(
            !reason.is_empty() && !reason.to_lowercase().contains("not written"),
            "{name}: bad reason"
        );
    }
}

#[test]
fn harness_and_registration_cover_the_list() {
    // The registration table and the harness both expand `udf_list.h`, so each listed function is checked.
    let harness = read("excel-xll/tests/harness.c");
    assert!(harness.contains("rows_u") && harness.contains("#include \"udf_list.h\""));
    let xll = read("excel-xll/src/xll.c");
    assert!(xll.contains("registrations_u") && xll.contains("_propagate"));
}
