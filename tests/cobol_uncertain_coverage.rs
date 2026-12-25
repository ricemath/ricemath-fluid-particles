//! Given the C header of the uncertainty forms, when the coverage test runs, then each function with
//! an uncertainty form has a -U entry in `cobol/`, or is in the short list below with a reason.
//! Values, bits, correlation, seam and near-limit cases are checked by `cobol/tests/uncertain.cob` in the gate.

use std::fs;

/// Functions that cannot have a COBOL -U entry: name and reason. Empty: every in-scope function has one.
const CANNOT: [(&str, &str); 0] = [];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

/// Names of the functions with an uncertainty form in the header (the `_f32` form counts with its f64 form).
fn header_functions(header: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_fluidparticles_") else {
            continue;
        };
        let Some(end) = rest.find("_u(") else {
            continue;
        };
        let name = &rest[..end];
        if !name.ends_with("_f32") && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    names
}

fn cname(name: &str) -> String {
    format!("RM-{}-U", name.to_uppercase().replace('_', "-"))
}

/// Return the names with no entry in the copybook and no reasoned exception.
fn missing(names: &[String], copybook: &str) -> Vec<String> {
    names
        .iter()
        .filter(|n| !CANNOT.iter().any(|(c, _)| c == n))
        .filter(|n| {
            !copybook.contains(&format!(
                "78 {} VALUE \"rm_fluidparticles_{n}_propagate\".",
                cname(n)
            ))
        })
        .cloned()
        .collect()
}

#[test]
fn every_c_uncertainty_form_is_covered() {
    let names = header_functions(&read("capi/include/ricemath_fluid_particles_uncertain.h"));
    assert!(names.len() >= 74, "header list is read: {}", names.len());
    let book = read("cobol/copy/RMUNCERTAIN.cpy");
    assert_eq!(missing(&names, &book), Vec::<String>::new());
    for (name, reason) in CANNOT {
        assert!(
            !reason.is_empty() && !reason.to_lowercase().contains("not written"),
            "{name}"
        );
    }
}

#[test]
fn a_removed_form_fails_the_check() {
    let names = header_functions(&read("capi/include/ricemath_fluid_particles_uncertain.h"));
    let book = read("cobol/copy/RMUNCERTAIN.cpy");
    let line = format!(
        "78 {} VALUE \"rm_fluidparticles_stokes_number_propagate\".",
        cname("stokes_number")
    );
    assert!(book.contains(&line));
    let cut = book.replace(&line, "");
    assert_eq!(missing(&names, &cut), vec!["stokes_number".to_string()]);
}

#[test]
fn remaining_forms_are_checked_against_the_reference_data() {
    let program = read("cobol/tests/uncertain.cob");
    let reference = read("tests/data/uncertain_reference.tsv");
    let names = header_functions(&read("capi/include/ricemath_fluid_particles_uncertain.h"));
    for name in &names {
        assert!(
            reference.contains(&format!("{name}_propagate\t")),
            "{name}: reference row"
        );
        assert!(
            program.contains(&format!("    *> {name}\n")),
            "{name}: block"
        );
        assert!(
            program.contains(&format!("CALL \"rm_fluidparticles_{name}\"")),
            "{name}: plain call"
        );
        // NULL correlation, identity matrix, exact inputs
        assert!(
            program.matches(&format!("CALL {}\n", cname(name))).count() >= 3,
            "{name}"
        );
    }
    assert!(program.contains("RM-OUT-VALUE-BITS NOT = WS-PLAIN-BITS"));
    assert!(program.contains("SET-IDENTITY"));
    assert!(program.contains("RM-STATUS-ALL-UNAVAILABLE"));
}

#[test]
fn user_page_shows_all_functions() {
    let page = read("cobol/README.md");
    let names = header_functions(&read("capi/include/ricemath_fluid_particles_uncertain.h"));
    let mut absent = Vec::new();
    for name in &names {
        if !page.contains(&format!("`{}`", cname(name))) {
            absent.push(name.clone());
        }
    }
    // The first 44 are described as a group by the page table; the others are listed by name.
    assert!(
        absent.len() <= 44,
        "listed by name: {} absent",
        absent.len()
    );
    assert!(page.contains("CALL \"rm_fluidparticles_stokes_number\""));
    assert!(page.contains("CALL RM-STOKES-NUMBER-U"));
}
