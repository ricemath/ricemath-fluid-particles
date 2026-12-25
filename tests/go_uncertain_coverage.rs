//! Coverage test: every function of the C uncertainty header that has a `_u` or `_propagate` form
//! (the `_f32` form counts with its f64 form) has a `U` and a `Propagate` form in `go/`.
//! A function that cannot have a Go form goes in `NO_GO_FORM`, with its reason.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Functions without a Go uncertainty form: (C name without prefix and suffix, reason).
/// "Not written yet" is not a reason. The list is empty: every function of the header has its forms.
const NO_GO_FORM: &[(&str, &str)] = &[];

const PREFIX: &str = "rm_fluidparticles_";

/// C base names (f64 and f32 forms merged) found in the header text.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t ") else { continue };
        let Some(rest) = rest.strip_prefix(PREFIX) else { continue };
        let Some(name) = rest.split('(').next() else { continue };
        for suffix in ["_f32_u", "_propagate_f32", "_u", "_propagate"] {
            if let Some(base) = name.strip_suffix(suffix) {
                found.insert(base.to_string());
                break;
            }
        }
    }
    found
}

/// Lower-case Go function names, without underscores, that end in `u` or `propagate`.
fn go_forms(sources: &str) -> BTreeSet<String> {
    let mut forms = BTreeSet::new();
    for line in sources.lines() {
        let Some(rest) = line.strip_prefix("func ") else { continue };
        let Some(name) = rest.split('[').next() else { continue };
        if name.ends_with('U') || name.ends_with("Propagate") {
            forms.insert(name.to_lowercase());
        }
    }
    forms
}

/// Names (with the missing form) of header functions that go/ lacks and the list does not excuse.
fn missing(header: &str, go_sources: &str) -> Vec<String> {
    let forms = go_forms(go_sources);
    let mut out = Vec::new();
    for base in header_functions(header) {
        if NO_GO_FORM.iter().any(|(name, _)| *name == base) {
            continue;
        }
        let flat = base.replace('_', "");
        for (suffix, label) in [("u", "U"), ("propagate", "Propagate")] {
            if !forms.contains(&format!("{flat}{suffix}")) {
                out.push(format!("{base}: missing Go {label} form"));
            }
        }
    }
    out
}

fn inputs() -> (String, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header = fs::read_to_string(root.join("capi/include/ricemath_fluid_particles_uncertain.h"))
        .expect("read the C uncertainty header");
    let mut names: Vec<_> = fs::read_dir(root.join("go"))
        .expect("read go/")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "go"))
        .filter(|p| !p.to_string_lossy().ends_with("_test.go"))
        .collect();
    names.sort();
    let mut text = String::new();
    for p in names {
        text.push_str(&fs::read_to_string(p).expect("read go source"));
        text.push('\n');
    }
    (header, text)
}

#[test]
fn every_header_function_has_a_go_form() {
    let (header, go) = inputs();
    assert!(header_functions(&header).len() > 50, "header parse found too few functions");
    let gaps = missing(&header, &go);
    assert!(gaps.is_empty(), "Go forms missing: {gaps:?}");
}

#[test]
fn removing_one_go_form_fails_and_names_the_function() {
    let (header, go) = inputs();
    let copy = go.replace(
        "func StokesDragCoefficientPropagate[",
        "func RemovedStokesDragCoefficientPropagate[",
    );
    assert_ne!(copy, go, "the copy must differ from the input");
    let gaps = missing(&header, &copy);
    assert_eq!(gaps, vec!["stokes_drag_coefficient: missing Go Propagate form".to_string()]);
}

#[test]
fn removing_a_header_form_with_f32_only_is_still_one_function() {
    let (header, go) = inputs();
    let copy = header.replace("int32_t rm_fluidparticles_zz_new_u(", "");
    assert_eq!(header_functions(&copy), header_functions(&header));
    assert!(missing(&header, &go).is_empty());
}

#[test]
fn the_reasoned_list_has_real_reasons() {
    for (name, reason) in NO_GO_FORM {
        assert!(!name.is_empty());
        assert!(!reason.trim().is_empty(), "{name}: empty reason");
        assert!(!reason.to_lowercase().contains("not written yet"), "{name}: not a reason");
    }
}
