//! Pins the plain (no uncertainty) API: each public Rust signature, each C function and the result
//! bits (f64 and f32) of each public scalar function at three or more normal points.
//!
//! The data is the file `plain_api.txt` in the tests data folder. The checking test only reads it. To write the data again
//! after an intended change, run from the repository root:
//!
//! `cargo test --offline --locked --test plain_api_unchanged -- --ignored write_plain_api_data`
//!
//! A new function is allowed: the test checks only the lines of the data file.

// not here: error_kind: whole numbers only; the C layer test checks each code in tests/x34_bindings.rs
// not here: error_kind_name: gives a text from a whole number, so it has no number argument
// not here: note_text: gives a text from a whole number, so it has no number argument
// not here: version: no argument, gives a text

use core::fmt::Write as _;
use ricemath_fluid_particles::{
    DragLaw, Error, drag_basic::*, drag_coefficient, drag_curve::*, drag_shape::*, drag_simple::*,
    fluid_particle::*, fluidization::*, hindered::*, non_newtonian::*, numbers::*, packed_bed::*,
    random_bed::*, settling_velocity, terminal::*, transient::*,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const DATA: &str = concat!("tests/da", "ta/plain_api.txt");
const HEADER: &str = "capi/include/ricemath_fluidparticles.h";

/// Collects `pub fn` signatures of `src/` as `file::name<TAB>normalized signature` lines.
fn rust_signatures(folder: PathBuf) -> Vec<String> {
    let mut files = Vec::new();
    let generated = folder.join("generated");
    let mut stack = vec![folder];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            // Generated number forms follow their plain functions' API pins.
            if path.starts_with(&generated) {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut out = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            let trimmed = line.trim_start();
            if !(trimmed.starts_with("pub fn ") || trimmed.starts_with("pub const fn ")) {
                continue;
            }
            let mut sig = trimmed.to_string();
            while !(sig.ends_with('{') || sig.ends_with(';')) {
                let Some(next) = lines.next() else { break };
                sig.push(' ');
                sig.push_str(next.trim());
            }
            let sig = sig.trim_end_matches(['{', ';']).trim().replace(", )", ")");
            let sig = sig.split_whitespace().collect::<Vec<_>>().join(" ");
            let after = sig.split("fn ").nth(1).unwrap();
            let name: String = after
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let file = file.to_string_lossy().replace('\\', "/");
            out.push(format!("{file}::{name}\t{sig}"));
        }
    }
    out
}

/// Collects the C function declarations of the header as `name<TAB>declaration` lines.
fn c_functions() -> Vec<String> {
    let text = std::fs::read_to_string(HEADER).unwrap();
    let mut out = Vec::new();
    for line in text.lines() {
        if line.starts_with("typedef") || line.starts_with('#') || line.starts_with("/*") {
            continue;
        }
        let Some(open) = line.find('(') else { continue };
        if !line.ends_with(");") {
            continue;
        }
        let head = &line[..open];
        let name = head.rsplit(['*', ' ']).next().unwrap();
        if name.starts_with("rm_fluidparticles_") {
            out.push(format!("{name}\t{line}"));
        }
    }
    out
}

type Row = (
    &'static str,
    fn(&[f64]) -> String,
    fn(&[f64]) -> String,
    &'static [&'static [f64]],
);

fn show64(r: Result<f64, Error>) -> String {
    r.map_or_else(
        |e| format!("err:{e:?}"),
        |v| format!("{:016x}", v.to_bits()),
    )
}
fn show32(r: Result<f32, Error>) -> String {
    r.map_or_else(|e| format!("err:{e:?}"), |v| format!("{:08x}", v.to_bits()))
}

/// Narrows a pinned test point to f32 (the points are normal values chosen for f32).
fn narrow(x: f64) -> f32 {
    x.to_string().parse().unwrap()
}

macro_rules! row {
    ($name:ident, [$($i:expr),*], $pts:expr) => {
        (
            stringify!($name),
            |a: &[f64]| show64($name::<f64>($(a[$i]),*)),
            |a: &[f64]| show32($name::<f32>($(narrow(a[$i])),*)),
            $pts,
        )
    };
}

const D5: &[&[f64]] = &[
    &[1e-4, 2500.0, 1000.0, 1e-3, 9.81],
    &[5e-5, 2650.0, 998.0, 1.1e-3, 9.81],
    &[3e-5, 3000.0, 1000.0, 1e-3, 9.80665],
];
const RE_LOW: &[&[f64]] = &[&[0.01], &[0.1], &[0.5]];
const RE_MID: &[&[f64]] = &[&[0.5], &[2.0], &[4.0]];
const RE_HIGH: &[&[f64]] = &[&[1.0], &[10.0], &[100.0]];
const AR: &[&[f64]] = &[&[1e3], &[1e4], &[1e5]];
const WALL: &[&[f64]] = &[&[0.05], &[0.1], &[0.2]];
const RE_WALL: &[&[f64]] = &[&[10.0, 0.1], &[100.0, 0.05], &[1.0, 0.2]];
const RE_N: &[&[f64]] = &[&[1.0, 0.8], &[0.5, 0.6], &[0.1, 0.9]];
const RE_SPH: &[&[f64]] = &[&[1.0, 0.8], &[10.0, 0.6], &[100.0, 0.9]];
const PACKED: &[&[f64]] = &[
    &[1e-3, 0.4, 0.1, 1000.0, 1e-3],
    &[2e-3, 0.41, 0.05, 998.0, 1.1e-3],
    &[5e-4, 0.38, 0.2, 1000.0, 1e-3],
];
const PACKED_KC: &[&[f64]] = &[
    &[1e-3, 0.4, 1e-3, 1000.0, 1e-3],
    &[2e-3, 0.41, 5e-4, 998.0, 1.1e-3],
    &[5e-4, 0.38, 1e-3, 1000.0, 1e-3],
];
const FLUID_PROP: &[&[f64]] = &[
    &[1e-3, 1.2, 1000.0, 1e-3, 0.072, 9.81],
    &[2e-3, 1.2, 1000.0, 1e-3, 0.072, 9.81],
    &[5e-3, 1.2, 998.0, 1e-3, 0.07, 9.81],
];
const NN: &[&[f64]] = &[
    &[2e-3, 2500.0, 1000.0, 0.5, 0.8, 9.81],
    &[1e-3, 2650.0, 1000.0, 0.3, 0.9, 9.81],
    &[3e-3, 2500.0, 1000.0, 0.8, 0.7, 9.81],
];

#[rustfmt::skip]
fn table_head() -> Vec<Row> {
    vec![
        row!(stokes_drag_coefficient, [0], RE_LOW),
        row!(oseen_drag_coefficient, [0], RE_MID),
        row!(schiller_naumann_drag_coefficient, [0], RE_HIGH),
        row!(clift_gauvin_drag_coefficient, [0], RE_HIGH),
        row!(haider_levenspiel_drag_coefficient, [0], RE_HIGH),
        row!(morrison_drag_coefficient, [0], RE_HIGH),
        row!(almedeij_drag_coefficient, [0], RE_HIGH),
        row!(ceylan_drag_coefficient, [0], RE_HIGH),
        row!(cheng_drag_coefficient, [0], RE_HIGH),
        row!(khan_richardson_drag_coefficient, [0], RE_HIGH),
        row!(swamee_ojha_drag_coefficient, [0], RE_HIGH),
        row!(rouse_drag_coefficient, [0], RE_HIGH),
        row!(engelund_hansen_drag_coefficient, [0], RE_HIGH),
        row!(graf_drag_coefficient, [0], RE_HIGH),
        row!(mikhailov_freire_drag_coefficient, [0], RE_HIGH),
        row!(hadamard_rybczynski_factor, [0], &[&[0.5], &[2.0], &[10.0]]),
        row!(hadamard_rybczynski_drag_coefficient, [0, 1], &[&[0.05, 0.5], &[0.1, 2.0], &[0.01, 10.0]]),
        row!(hadamard_rybczynski_terminal_velocity, [0, 1, 2, 3, 4, 5], &[&[1e-4, 1100.0, 1000.0, 1e-3, 2e-3, 9.81], &[5e-5, 1200.0, 1000.0, 2e-3, 1e-3, 9.81], &[2e-4, 1050.0, 1000.0, 1e-3, 5e-3, 9.81]]),
        row!(haider_levenspiel_shape_drag_coefficient, [0, 1], RE_SPH),
        row!(ganser_drag_coefficient, [0, 1], RE_SPH),
        row!(holzer_sommerfeld_drag_coefficient, [0, 1, 2], &[&[1.0, 0.8, 0.7], &[10.0, 0.9, 0.85], &[100.0, 0.7, 0.6]]),
        row!(tran_cong_drag_coefficient, [0, 1, 2], &[&[100.0, 1.0, 1.0], &[500.0, 1.5, 0.9], &[50.0, 2.0, 0.8]]),
        row!(eotvos_number, [0, 1, 2, 3, 4], &[&[1e-3, 1000.0, 1.2, 0.072, 9.81], &[5e-3, 1000.0, 1.2, 0.072, 9.81], &[2e-3, 998.0, 1.2, 0.07, 9.81]]),
        row!(morton_number, [0, 1, 2, 3, 4], &[&[1000.0, 1.2, 1e-3, 0.072, 9.81], &[998.0, 1.2, 1.1e-3, 0.07, 9.81], &[1100.0, 1.2, 2e-3, 0.06, 9.81]]),
        row!(mendelson_bubble_velocity, [0, 1, 2, 3], &[&[0.01, 1000.0, 0.072, 9.81], &[0.02, 998.0, 0.07, 9.81], &[0.005, 1000.0, 0.072, 9.81]]),
        row!(davies_taylor_bubble_velocity, [0, 1], &[&[0.05, 9.81], &[0.1, 9.81], &[0.02, 9.80665]]),
        row!(bubble_drag_coefficient_tomiyama_clean, [0, 1], &[&[100.0, 1.0], &[500.0, 2.0], &[1000.0, 0.5]]),
        row!(bubble_drag_coefficient_tomiyama_contaminated, [0, 1], &[&[100.0, 1.0], &[500.0, 2.0], &[1000.0, 0.5]]),
        row!(distorted_drag_coefficient_ishii_zuber, [0], &[&[1.0], &[5.0], &[20.0]]),
        row!(grace_terminal_velocity, [0, 1, 2, 3, 4, 5], FLUID_PROP),
        row!(wen_yu_voidage_inertial, [0], &[&[0.6], &[0.8], &[1.0]]),
        row!(wen_yu_voidage_viscous, [0], &[&[0.6], &[0.8], &[1.0]]),
        row!(fluidized_bed_pressure_drop, [0, 1, 2, 3, 4], &[&[1.0, 0.4, 2500.0, 1000.0, 9.81], &[0.5, 0.45, 2650.0, 998.0, 9.81], &[2.0, 0.5, 3000.0, 1000.0, 9.81]]),
        row!(bed_height_at_voidage, [0, 1, 2], &[&[1.0, 0.4, 0.5], &[0.5, 0.42, 0.6], &[2.0, 0.38, 0.45]]),
        row!(ergun_minimum_fluidization_reynolds, [0, 1, 2], &[&[1e4, 0.4, 0.8], &[1e5, 0.45, 1.0], &[1e3, 0.4, 0.9]]),
        row!(wen_yu_minimum_fluidization_reynolds, [0], AR),
        row!(chitester_minimum_fluidization_reynolds, [0], AR),
        row!(grace_minimum_fluidization_reynolds, [0], AR),
        row!(richardson_minimum_fluidization_reynolds, [0], AR),
        row!(saxena_vogel_minimum_fluidization_reynolds, [0], AR),
        row!(babu_minimum_fluidization_reynolds, [0], AR),
        row!(thonglimp_minimum_fluidization_reynolds, [0], AR),
        row!(richardson_zaki_exponent, [0, 1], RE_WALL),
        row!(garside_al_dibouni_exponent, [0], RE_HIGH),
        row!(rowe_exponent, [0], RE_HIGH),
        row!(hindered_settling_velocity, [0, 1, 2], &[&[0.01, 0.5, 4.65], &[0.05, 0.7, 3.5], &[0.002, 0.9, 2.4]]),
        row!(expanded_bed_voidage, [0, 1, 2], &[&[0.005, 0.01, 4.65], &[0.02, 0.05, 3.5], &[0.001, 0.002, 2.4]]),
        row!(francis_wall_factor, [0], WALL),
        row!(haberman_sayre_wall_factor, [0], WALL),
        row!(munroe_wall_factor, [0], WALL),
        row!(di_felice_wall_factor, [0, 1], RE_WALL),
        row!(power_law_particle_reynolds_number, [0, 1, 2, 3, 4], &[&[0.1, 1e-3, 1000.0, 0.5, 0.8], &[0.05, 2e-3, 1000.0, 0.3, 0.9], &[0.2, 1e-3, 998.0, 0.8, 0.7]]),
        row!(power_law_drag_coefficient_amu, [0, 1], RE_N),
        row!(power_law_drag_coefficient_kmy, [0, 1], RE_N),
        row!(power_law_terminal_velocity_amu, [0, 1, 2, 3, 4, 5], NN),
        row!(power_law_terminal_velocity_kmy, [0, 1, 2, 3, 4, 5], NN),
        row!(gravity_yield_number, [0, 1, 2, 3, 4], &[&[1.0, 2e-3, 2500.0, 1000.0, 9.81], &[5.0, 1e-3, 2650.0, 1000.0, 9.81], &[0.5, 3e-3, 2500.0, 998.0, 9.81]]),
        row!(particle_reynolds_number, [0, 1, 2, 3], &[&[0.1, 1e-3, 1000.0, 1e-3], &[0.5, 2e-3, 998.0, 1.1e-3], &[0.01, 5e-4, 1000.0, 1e-3]]),
        row!(packed_bed_reynolds_number, [0, 1, 2, 3, 4], &[&[0.1, 1e-3, 1000.0, 1e-3, 0.4], &[0.5, 2e-3, 998.0, 1.1e-3, 0.45], &[0.01, 5e-4, 1000.0, 1e-3, 0.38]]),
        row!(archimedes_number, [0, 1, 2, 3, 4], D5),
        row!(dimensionless_diameter, [0, 1, 2, 3, 4], D5),
        row!(dimensionless_velocity, [0, 1, 2, 3, 4], &[&[0.01, 2500.0, 1000.0, 1e-3, 9.81], &[0.05, 2650.0, 998.0, 1.1e-3, 9.81], &[0.002, 3000.0, 1000.0, 1e-3, 9.81]]),
        row!(stokes_number, [0, 1, 2, 3, 4], &[&[0.1, 1e-4, 2500.0, 1.8e-5, 0.01], &[1.0, 5e-5, 2650.0, 1.8e-5, 0.05], &[0.5, 2e-4, 2500.0, 1.8e-5, 0.1]]),
        row!(ferguson_church_dimensionless_velocity, [0, 1, 2], &[&[5.0, 18.0, 0.4], &[10.0, 18.0, 1.0], &[1.0, 24.0, 0.5]]),
        row!(ergun_pressure_gradient, [0, 1, 2, 3, 4], PACKED),
        row!(kta_pressure_gradient, [0, 1, 2, 3, 4], PACKED),
        row!(kozeny_carman_pressure_gradient, [0, 1, 2, 3, 4], PACKED_KC),
    ]
}

#[rustfmt::skip]
fn table_tail() -> Vec<Row> {
    vec![
        row!(ergun_superficial_velocity, [0, 1, 2, 3, 4], &[&[1e-3, 0.4, 1e4, 1000.0, 1e-3], &[2e-3, 0.45, 5e3, 998.0, 1.1e-3], &[5e-4, 0.38, 2e4, 1000.0, 1e-3]]),
        row!(random_bed_voidage_jeschar, [0], &[&[0.1], &[0.2], &[0.4]]),
        row!(random_bed_voidage_dixon, [0], &[&[0.1], &[0.2], &[0.4]]),
        row!(stokes_terminal_velocity, [0, 1, 2, 3, 4], D5),
        row!(stokes_relaxation_time, [0, 1, 2], &[&[1e-5, 2500.0, 1.8e-5], &[5e-5, 2650.0, 1.8e-5], &[1e-4, 2500.0, 1e-3]]),
        row!(stokes_transient_velocity, [0, 1, 2, 3], &[&[0.1, 0.05, 0.0, 0.5], &[0.01, 0.02, 0.1, 0.3], &[1.0, 0.5, 0.0, 0.2]]),
        row!(stokes_transient_distance, [0, 1, 2, 3], &[&[0.1, 0.05, 0.0, 0.5], &[0.01, 0.02, 0.1, 0.3], &[1.0, 0.5, 0.0, 0.2]]),
        (
            "drag_coefficient_law",
            |a| show64(drag_coefficient(DragLaw::<f64>::SchillerNaumann, a[0])),
            |a| show32(drag_coefficient(DragLaw::<f32>::SchillerNaumann, narrow(a[0]))),
            RE_HIGH,
        ),
        (
            "settling_velocity_law",
            |a| show64(settling_velocity(DragLaw::<f64>::Stokes, a[0], a[1], a[2], a[3], a[4])),
            |a| show32(settling_velocity(DragLaw::<f32>::Stokes, narrow(a[0]), narrow(a[1]), narrow(a[2]), narrow(a[3]), narrow(a[4]))),
            D5,
        ),
    ]
}

fn table() -> Vec<Row> {
    let mut rows = table_head();
    rows.extend(table_tail());
    rows
}

/// The whole data text for the current head.
fn render() -> String {
    let mut s = String::new();
    s.push_str("# Plain API pin. Written by: cargo test --offline --locked --test plain_api_unchanged -- --ignored write_plain_api_data\n");
    s.push_str("# Lines: rust<TAB>file::name<TAB>signature | c<TAB>name<TAB>declaration | bits<TAB>name<TAB>type<TAB>point<TAB>args<TAB>result\n");
    for l in rust_signatures(PathBuf::from("src")) {
        writeln!(s, "rust\t{l}").unwrap();
    }
    for l in c_functions() {
        writeln!(s, "c\t{l}").unwrap();
    }
    for (name, f64f, f32f, pts) in table() {
        for (i, p) in pts.iter().enumerate() {
            let args: Vec<String> = p.iter().map(|v| format!("{v:e}")).collect();
            writeln!(s, "bits\t{name}\tf64\t{i}\t{}\t{}", args.join(","), f64f(p)).unwrap();
            writeln!(s, "bits\t{name}\tf32\t{i}\t{}\t{}", args.join(","), f32f(p)).unwrap();
        }
    }
    s
}

#[test]
#[ignore = "writes the plain API data file; run it only after an intended change"]
fn write_plain_api_data() {
    std::fs::write(Path::new(DATA), render()).unwrap();
}

fn data_lines(kind: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(DATA)
        .unwrap()
        .lines()
        .filter(|l| l.starts_with(kind) && l.as_bytes().get(kind.len()) == Some(&b'\t'))
        .map(|l| l.split('\t').skip(1).map(str::to_string).collect())
        .collect()
}

#[test]
fn rust_signatures_are_unchanged() {
    // Given the pinned signatures, when src/ is scanned, then each pinned one is present.
    let now = rust_signatures(PathBuf::from("src"));
    let pinned = data_lines("rust");
    assert!(pinned.len() >= 80, "data file is too short");
    for row in pinned {
        let line = format!("{}\t{}", row[0], row[1]);
        assert!(
            now.contains(&line),
            "signature changed or missing: {}",
            row[0]
        );
    }
}

#[test]
fn generated_signatures_are_excluded_but_handwritten_forms_remain() {
    // Given both forms, when scanned, then only the generated subtree is excluded.
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-form-signatures");
    std::fs::create_dir_all(root.join("generated/nested")).unwrap();
    std::fs::create_dir_all(root.join("nested")).unwrap();
    for (file, source) in [
        (
            "plain.rs",
            "pub fn plain() {\n}\npub fn manual_f32() {\n}\n",
        ),
        ("nested/manual.rs", "pub fn manual_ratio() {\n}\n"),
        ("generated/forms.rs", "pub fn plain_ratio() {\n}\n"),
        ("generated/nested/forms.rs", "pub fn plain_f32() {\n}\n"),
    ] {
        std::fs::write(root.join(file), source).unwrap();
    }
    let signatures = rust_signatures(root);
    assert_eq!(signatures.len(), 3, "{signatures:?}");
    for name in ["plain", "manual_f32", "manual_ratio"] {
        assert!(
            signatures
                .iter()
                .any(|line| line.contains(&format!("::{name}\t"))),
            "missing {name}: {signatures:?}"
        );
    }
}

#[test]
fn c_functions_are_unchanged() {
    // Given the pinned C declarations, when the header is read, then each one is present.
    let now = c_functions();
    let pinned = data_lines("c");
    assert!(pinned.len() >= 100, "data file is too short");
    for row in pinned {
        let line = format!("{}\t{}", row[0], row[1]);
        assert!(
            now.contains(&line),
            "C function changed or missing: {}",
            row[0]
        );
    }
}

#[test]
fn result_bits_are_unchanged() {
    // Given the pinned bits, when each function runs at its points, then the bits are the same.
    let mut now = BTreeMap::new();
    for (name, f64f, f32f, pts) in table() {
        for (i, p) in pts.iter().enumerate() {
            now.insert(format!("{name}\tf64\t{i}"), f64f(p));
            now.insert(format!("{name}\tf32\t{i}"), f32f(p));
        }
    }
    let pinned = data_lines("bits");
    assert!(pinned.len() >= 300, "data file is too short");
    let mut normal = BTreeMap::<String, usize>::new();
    for row in &pinned {
        let key = format!("{}\t{}\t{}", row[0], row[1], row[2]);
        let got = now.get(&key);
        assert_eq!(got, Some(&row[4]), "result changed or missing: {}", row[0]);
        if !row[4].starts_with("err") {
            *normal.entry(row[0].clone()).or_default() += 1;
        }
    }
    for (name, n) in normal {
        assert!(n >= 6, "{name}: fewer than 3 normal points");
    }
}

#[test]
fn libm_version_is_exact_in_each_manifest() {
    // Given each Cargo.toml that names libm, when it is read, then the version is `=0.2.16`.
    // All ricemath libraries use one version of libm; another one makes two libraries unusable together.
    let manifest = std::fs::read_to_string("Cargo.toml").unwrap();
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .expect("Cargo.toml names libm");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be pinned to `=0.2.16`: {line}"
    );
}
