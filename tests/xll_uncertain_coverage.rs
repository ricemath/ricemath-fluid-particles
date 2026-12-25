//! Row FPART-UNCERTAIN-XLL-3: Given the C header of the uncertainty forms, when the coverage test runs,
//! then each function with a `_u` or `_propagate` form has a `_U` form in `excel-xll/`, or is in the
//! short list `CANNOT` with a reason. The test reads only the header, `excel-xll/src/` and the user
//! page; it reads no logfile.

use std::collections::BTreeSet;

/// Functions that cannot have an XLL `_U` form: name and reason. "Not written yet" is not a reason.
/// Empty: the law-code functions of `udf_list.h` have no uncertain form in the C header either.
const CANNOT: [(&str, &str); 0] = [];

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Functions with a `_u` or `_propagate` form in the C header; the `_f32` form counts with its f64 form.
fn capi_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for part in header.split("rm_fluidparticles_").skip(1) {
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

/// Functions that `udf_list.h` registers with a `_U` form (a law-code shape has none).
fn xll_names(list: &str) -> BTreeSet<String> {
    list.lines()
        .filter_map(|l| l.strip_prefix("UDF("))
        .map(|rest| rest.split(',').map(str::trim).collect::<Vec<_>>())
        .filter(|f| !f[2].starts_with("LAW"))
        .map(|f| f[0].to_string())
        .collect()
}

fn missing(header: &str, list: &str) -> Vec<String> {
    let have = xll_names(list);
    capi_names(header)
        .into_iter()
        .filter(|n| !have.contains(n) && !CANNOT.iter().any(|c| c.0 == n))
        .collect()
}

const HEADER: &str = "capi/include/ricemath_fluid_particles_uncertain.h";
const LIST: &str = "excel-xll/src/udf_list.h";

#[test]
fn all_forms_covered() {
    let m = missing(&read(HEADER), &read(LIST));
    assert!(
        m.is_empty(),
        "no _U form in excel-xll/ and no reason: {m:?}"
    );
}

#[test]
fn removed_form_is_caught() {
    let list = read(LIST);
    let victim = xll_names(&list).into_iter().next().expect("a function");
    let copy: String = list
        .lines()
        .filter(|l| !l.starts_with(&format!("UDF({victim},")))
        .collect::<Vec<_>>()
        .join("\n");
    let m = missing(&read(HEADER), &copy);
    assert_eq!(m, vec![victim]);
}

#[test]
fn exclusions_have_reasons() {
    for (name, reason) in CANNOT {
        assert!(!name.is_empty());
        let r = reason.to_lowercase();
        assert!(
            r.len() > 10 && !r.contains("not written yet"),
            "{name}: weak reason"
        );
    }
}

#[test]
fn registered_forms_have_a_c_form() {
    let capi = capi_names(&read(HEADER));
    for n in xll_names(&read(LIST)) {
        assert!(
            capi.contains(&n),
            "_U without a propagate form in capi: {n}"
        );
    }
}

#[test]
fn user_page_lists_functions() {
    let page = read("docs/excel-xll.md");
    for n in xll_names(&read(LIST)) {
        let up = n.to_uppercase();
        assert!(
            page.contains(&format!("`=FLUIDPARTICLES.{up}(")),
            "{n}: no plain example"
        );
        assert!(
            page.contains(&format!("`=FLUIDPARTICLES.{up}_U(")),
            "{n}: no uncertainty example"
        );
    }
}

#[test]
fn gate_runs_the_coverage_test() {
    assert!(read("tools/gate.sh").contains("--test xll_uncertain_coverage"));
}
