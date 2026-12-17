//! x34 bindings: the later-work list is fixed, and the MATLAB, Office.js and XLL parts hold no
//! binding for those functions. Reads only files of this repository.
use std::fs;

const LATER_WORK: [&str; 2] = ["basset_history_force", "particle_trajectory_step"];

const BUILT: [&str; 16] = [
    "power_law_particle_reynolds_number",
    "power_law_drag_coefficient_amu",
    "power_law_drag_coefficient_kmy",
    "power_law_terminal_velocity_amu",
    "power_law_terminal_velocity_kmy",
    "gravity_yield_number",
    "eotvos_number",
    "morton_number",
    "mendelson_bubble_velocity",
    "davies_taylor_bubble_velocity",
    "bubble_drag_coefficient_tomiyama_clean",
    "bubble_drag_coefficient_tomiyama_contaminated",
    "distorted_drag_coefficient_ishii_zuber",
    "grace_terminal_velocity",
    "random_bed_voidage_jeschar",
    "random_bed_voidage_dixon",
];

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {}", path, e))
}

#[test]
fn x34_later_work_list_is_fixed() {
    let doc = read("docs/expansion/x34-non-newtonian-fluids-bubbles.md");
    let line = doc
        .lines()
        .find(|l| l.contains("are not in MATLAB"))
        .expect("doc line on later work");
    assert!(line.contains("not in MATLAB"));
    assert!(doc.contains(LATER_WORK[0]) && doc.contains(LATER_WORK[1]));
    assert_eq!(
        LATER_WORK,
        ["basset_history_force", "particle_trajectory_step"]
    );
}

#[test]
fn x34_functions_have_bindings_and_later_work_has_none() {
    let table = read("matlab/generated/ricemath_fluidparticles_mex_table.h");
    let udf = read("excel-xll/src/udf_list.h").to_lowercase();
    let funcs = read("excel/generated/functions.json").to_lowercase();
    for f in BUILT {
        assert!(table.contains(f), "matlab {}", f);
        assert!(funcs.contains(f), "office.js {}", f);
        assert!(udf.contains(f), "xll {}", f);
    }
    for f in LATER_WORK {
        assert!(!table.contains(f), "matlab {}", f);
        assert!(!funcs.contains(f), "office.js {}", f);
        assert!(!udf.contains(f), "xll {}", f);
    }
}
