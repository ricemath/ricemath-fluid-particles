//! Row FPART-UNCERTAIN-XLL-2C: group 3 (the last group) of the missing `_U` worksheet functions of `excel-xll/`.
//! The test computes the lists from `capi/include/`, `excel-xll/src/udf_list.h` and
//! `docs/uncertainty-scope.md`; it stores no list in a file.

use std::collections::BTreeSet;

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Functions with a `_u` or `_propagate` form in the C header; the `_f32` form counts with its f64 form.
fn capi_names() -> BTreeSet<String> {
    let text = read("capi/include/ricemath_fluid_particles_uncertain.h");
    let mut names = BTreeSet::new();
    for part in text.split("rm_fluidparticles_").skip(1) {
        let ident: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        for suffix in ["_propagate", "_u"] {
            if let Some(base) = ident.strip_suffix(suffix) {
                names.insert(base.strip_suffix("_f32").unwrap_or(base).to_string());
            }
        }
    }
    names
}

/// Functions that `udf_list.h` registers. A law shape has no `_U` form in the XLL.
fn xll_names() -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut with_u, mut law) = (BTreeSet::new(), BTreeSet::new());
    for line in read("excel-xll/src/udf_list.h").lines() {
        let Some(rest) = line.strip_prefix("UDF(") else {
            continue;
        };
        let fields: Vec<&str> = rest.split(',').map(str::trim).collect();
        if fields[2].starts_with("LAW") {
            law.insert(fields[0].to_string());
        } else {
            with_u.insert(fields[0].to_string());
        }
    }
    (with_u, law)
}

/// Rows of the scope document that have a reason: (name, scope, reason).
fn scope_rows() -> Vec<(String, String, String)> {
    read("docs/uncertainty-scope.md")
        .lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            (cells.len() >= 6 && cells[1].starts_with('`')).then(|| {
                (
                    cells[1].trim_matches('`').to_string(),
                    cells[3].to_string(),
                    cells[4].to_string(),
                )
            })
        })
        .collect()
}

fn excluded() -> BTreeSet<String> {
    scope_rows()
        .into_iter()
        .filter(|r| r.1 == "not in scope")
        .map(|r| r.0)
        .collect()
}

/// Group 3: every function still missing after groups 1 and 2, with no written reason.
fn group3() -> Vec<String> {
    let (with_u, law) = xll_names();
    let skip = excluded();
    capi_names()
        .into_iter()
        .filter(|n| !with_u.contains(n) && !law.contains(n) && !skip.contains(n))
        .collect()
}

#[test]
fn no_function_is_missing() {
    let missing = group3();
    assert!(
        missing.is_empty(),
        "no _U form and no written reason: {missing:?}"
    );
}

#[test]
fn exclusions_have_reasons() {
    let (_, law) = xll_names();
    let rows = scope_rows();
    for name in &law {
        let row = rows.iter().find(|r| &r.0 == name);
        let reason = row.map(|r| r.2.to_lowercase()).unwrap_or_default();
        assert!(
            row.is_some_and(|r| r.1 == "not in scope"),
            "{name}: no exclusion row"
        );
        assert!(
            reason.len() > 10 && !reason.contains("not written yet"),
            "{name}: weak reason"
        );
    }
    for (name, scope, reason) in rows {
        if scope == "not in scope" {
            assert!(
                !reason.to_lowercase().contains("not written yet"),
                "{name}: weak reason"
            );
        }
    }
}

#[test]
fn every_registered_function_has_a_c_uncertain_form_and_a_harness_case() {
    let capi = capi_names();
    let (with_u, _) = xll_names();
    for name in &with_u {
        assert!(
            capi.contains(name),
            "_U without a propagate form in capi: {name}"
        );
    }
    let harness = read("excel-xll/tests/harness.c");
    assert!(harness.contains("rows_u") && harness.contains("udf_list.h"));
}
