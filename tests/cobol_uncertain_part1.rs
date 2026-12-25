//! Given the first third of the missing COBOL uncertainty forms, when the generated files are read,
//! then each function has its -U entry, its reference check and a user-page example.
//! The values and bits are checked by the COBOL program (`cobol/tests/uncertain.cob`) in the gate.

use std::fs;

const PART1: [&str; 10] = [
    "bubble_drag_coefficient_tomiyama_clean",
    "bubble_drag_coefficient_tomiyama_contaminated",
    "davies_taylor_bubble_velocity",
    "di_felice_wall_factor",
    "dimensionless_diameter",
    "dimensionless_velocity",
    "distorted_drag_coefficient_ishii_zuber",
    "eotvos_number",
    "ferguson_church_dimensionless_velocity",
    "francis_wall_factor",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file is readable")
}

#[test]
fn each_new_function_has_a_u_entry() {
    let book = read("cobol/copy/RMUNCERTAIN.cpy");
    let header = read("capi/include/ricemath_fluid_particles_uncertain.h");
    for name in PART1 {
        let cname = format!("RM-{}-U", name.to_uppercase().replace('_', "-"));
        let call = format!("VALUE \"rm_fluidparticles_{name}_propagate\".");
        assert!(
            book.contains(&format!("78 {cname} {call}")),
            "{name}: entry"
        );
        assert!(
            book.contains(&format!("78 {cname}-N VALUE ")),
            "{name}: count"
        );
        assert!(
            header.contains(&format!("rm_fluidparticles_{name}_propagate(")),
            "{name}: C function"
        );
    }
}

#[test]
fn new_forms_are_checked_against_the_reference_data() {
    let program = read("cobol/tests/uncertain.cob");
    let reference = read("tests/data/uncertain_reference.tsv");
    for name in PART1 {
        let cname = format!("RM-{}-U", name.to_uppercase().replace('_', "-"));
        assert!(
            reference.contains(&format!("{name}_propagate\t")),
            "{name}: reference row"
        );
        assert!(
            program.contains(&format!("    *> {name}\n")),
            "{name}: block"
        );
        // plain call, then the -U call with NULL correlation and with the identity matrix
        assert!(
            program.contains(&format!("CALL \"rm_fluidparticles_{name}\"")),
            "{name}: plain call"
        );
        assert_eq!(
            program.matches(&format!("CALL {cname}\n")).count(),
            3,
            "{name}: three -U calls"
        );
    }
    // Value bits, correlation case, near-limit and unavailable output are checked by the program.
    assert!(program.contains("RM-OUT-VALUE-BITS NOT = WS-PLAIN-BITS"));
    assert!(program.contains("SET-IDENTITY"));
    assert!(program.contains("RM-STATUS-ALL-UNAVAILABLE"));
}

#[test]
fn user_page_shows_both_examples() {
    let page = read("cobol/README.md");
    for name in PART1 {
        let cname = format!("RM-{}-U", name.to_uppercase().replace('_', "-"));
        assert!(
            page.contains(&format!("`{cname}`")),
            "{name}: listed on the page"
        );
    }
    assert!(
        page.contains("CALL \"rm_fluidparticles_eotvos_number\""),
        "plain example"
    );
    assert!(
        page.contains("CALL RM-EOTVOS-NUMBER-U"),
        "uncertainty example"
    );
}
