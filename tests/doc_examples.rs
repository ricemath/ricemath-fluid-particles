//! Runnable README and guide examples, using only the crate root API.

use core::fmt::Write as _;
use ricemath_fluid_particles::{
    DragLaw, Error, archimedes_number, settling_velocity, stokes_drag_coefficient,
};

#[test]
fn readme_quick_start_settling_velocity_of_sand_in_water() {
    let v = settling_velocity(
        DragLaw::SchillerNaumann,
        1e-4,    // diameter, m
        2650.0,  // particle density, kg/m^3
        1000.0,  // fluid density, kg/m^3
        1e-3,    // dynamic viscosity, Pa s
        9.80665, // gravity, m/s^2
    )
    .unwrap();
    assert!(v > 0.0 && v < 0.02);
}

#[test]
fn readme_errors_out_of_range_and_invalid_input() {
    // Stokes' law is stated for Re <= 1 only.
    assert!(matches!(
        stokes_drag_coefficient(10.0_f64),
        Err(Error::OutOfRange { .. })
    ));
    // A zero diameter is not a physical input.
    assert!(matches!(
        archimedes_number(0.0_f64, 2650.0, 1000.0, 1e-3, 9.80665),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn readme_f32_same_call_as_f64() {
    assert_eq!(stokes_drag_coefficient(0.25_f32), Ok(96.0_f32));
    assert_eq!(stokes_drag_coefficient(0.25_f64), Ok(96.0_f64));
}

#[test]
fn guide_pages_have_matching_runnable_examples() {
    // Given each guide, when its Rust blocks are read, then each has a matching test body.
    let source = include_str!("doc_examples.rs");
    for page in [
        "drag-coefficient-of-a-sphere",
        "drag-coefficient-of-a-non-spherical-particle",
        "terminal-settling-velocity",
        "transient-settling-under-stokes-drag",
        "hindered-settling-and-bed-expansion",
        "packed-bed-pressure-drop",
        "minimum-fluidization-reynolds-number",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/guide")
            .join(format!("{page}.md"));
        let guide = std::fs::read_to_string(path).unwrap();
        let mut blocks = 0;
        for block in guide.split("```rust\n").skip(1) {
            blocks += 1;
            let body = block.split_once("```").unwrap().0.trim_end();
            let indented = body.replace('\n', "\n    ").replace("\n    \n", "\n\n");
            let name = format!("guide_{}_block_{blocks}", page.replace('-', "_"));
            assert!(
                source.contains(&format!("fn {name}() {{\n    {indented}\n}}")),
                "{page} block {blocks} must match its test body"
            );
        }
        assert!(blocks > 0, "{page} needs a Rust example");
    }
}

#[test]
fn guide_drag_coefficient_of_a_sphere_block_1() {
    use ricemath_fluid_particles::{Error, schiller_naumann_drag_coefficient};
    use std::io::Write;
    let re = 100.0_f64; // particle Reynolds number, dimensionless
    let cd = schiller_naumann_drag_coefficient(re).unwrap();
    writeln!(std::io::stdout(), "Cd = {cd}").unwrap();
    assert!(cd.is_finite() && cd > 0.0);
    assert!(matches!(
        schiller_naumann_drag_coefficient(0.0_f64),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        schiller_naumann_drag_coefficient(1001.0_f64),
        Err(Error::OutOfRange { .. })
    ));
}

#[test]
fn guide_drag_coefficient_of_a_non_spherical_particle_block_1() {
    use ricemath_fluid_particles::{
        ganser_drag_coefficient, haider_levenspiel_shape_drag_coefficient,
    };
    use std::io::{Write, stdout};
    let re = 100.0_f64; // based on equal-volume sphere diameter; dimensionless
    let sphericity = 0.7; // equal-volume sphere surface / particle surface; dimensionless
    let haider = haider_levenspiel_shape_drag_coefficient(re, sphericity).unwrap();
    let ganser = ganser_drag_coefficient(re, sphericity).unwrap();
    writeln!(stdout(), "Cd: Haider-Levenspiel {haider}; Ganser {ganser}").unwrap();
    assert!(haider.is_finite() && haider > 0.0);
    assert!(ganser.is_finite() && ganser > 0.0);
}

#[test]
fn guide_terminal_settling_velocity_block_1() {
    use ricemath_fluid_particles::{DragLaw, settling_velocity};
    use std::io::Write;
    let speed = settling_velocity(
        DragLaw::SchillerNaumann,
        1e-4_f64, // diameter, m
        2650.0,   // particle density, kg/m^3
        1000.0,   // fluid density, kg/m^3
        1e-3,     // dynamic viscosity, Pa s
        9.80665,  // gravity, m/s^2
    )
    .unwrap();
    writeln!(std::io::stdout(), "Terminal speed = {speed} m/s").unwrap();
    assert!(speed.is_finite() && speed > 0.0);
}

#[test]
fn guide_transient_settling_under_stokes_drag_block_1() {
    use ricemath_fluid_particles::{
        stokes_relaxation_time, stokes_terminal_velocity, stokes_transient_distance,
        stokes_transient_velocity,
    };
    use std::io::Write;
    let diameter = 1e-4_f64; // m
    let tau = stokes_relaxation_time(diameter, 2650.0, 1e-3).unwrap(); // kg/m^3, Pa s; result s
    let terminal = stokes_terminal_velocity(diameter, 2650.0, 1000.0, 1e-3, 9.80665).unwrap();
    let time = tau; // s; downward is positive, initially at rest
    let velocity = stokes_transient_velocity(time, tau, 0.0, terminal).unwrap();
    let distance = stokes_transient_distance(time, tau, 0.0, terminal).unwrap();
    writeln!(
        std::io::stdout(),
        "tau = {tau} s; velocity = {velocity} m/s; displacement = {distance} m"
    )
    .unwrap();
    assert!(velocity > 0.0 && velocity < terminal);
    assert!(distance > 0.0 && distance < terminal * time);
    assert_eq!(stokes_transient_velocity(0.0, tau, 0.0, terminal), Ok(0.0));
}

#[test]
fn guide_hindered_settling_and_bed_expansion_block_1() {
    use ricemath_fluid_particles::{
        expanded_bed_voidage, hindered_settling_velocity, richardson_zaki_exponent,
    };
    use std::io::Write;
    let re = 100.0_f64; // isolated particle's terminal Reynolds number, dimensionless
    let n = richardson_zaki_exponent(re, 0.0).unwrap(); // diameter/vessel diameter; negligible confinement
    let terminal = 0.02; // isolated-particle terminal speed, m/s
    let voidage = 0.8; // fluid volume fraction, dimensionless
    let velocity = hindered_settling_velocity(terminal, voidage, n).unwrap();
    let recovered = expanded_bed_voidage(velocity, terminal, n).unwrap();
    writeln!(
        std::io::stdout(),
        "n = {n}; velocity = {velocity} m/s; voidage = {recovered}"
    )
    .unwrap();
    assert!(velocity > 0.0 && velocity < terminal);
    assert!((recovered - voidage).abs() <= 16.0 * f64::EPSILON);
    assert_eq!(expanded_bed_voidage(0.0, terminal, n), Ok(0.0));
}

#[test]
fn readme_and_guide_links_resolve_to_repository_files() {
    // Given the documentation, when local links are followed, then every target is a repository file.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    let root = root.canonicalize().unwrap();
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split_once(')').unwrap().0;
            let file = target.split('#').next().unwrap();
            let file = file
                .strip_prefix("https://github.com/ricemath/ricemath-fluid-particles/blob/main/")
                .map_or(file.to_string(), |rest| {
                    format!("{}/{rest}", root.display())
                });
            let file = file.as_str();
            if file.starts_with("https://") {
                continue;
            }
            let resolved = if file.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(file)
            };
            assert!(
                resolved.is_file(),
                "{}: broken link {target}",
                page.display()
            );
            assert!(resolved.canonicalize().unwrap().starts_with(&root));
        }
    }
}

#[test]
fn guide_index_covers_readme_task_groups_and_questions() {
    // Given README task groups, when the index is opened, then each has a linked guide and a question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let groups = readme.split_once("## What you can calculate\n").unwrap().1;
    let groups = groups.split_once("\n## ").unwrap().0;
    for link in groups.split("](").skip(1) {
        let target = link.split_once(')').unwrap().0;
        let target = target
            .strip_prefix("https://github.com/ricemath/ricemath-fluid-particles/blob/main/")
            .unwrap();
        let page = target.strip_prefix("docs/guide/").unwrap();
        assert!(root.join(target).is_file(), "missing task guide: {target}");
        assert!(
            index.contains(&format!("]({page})")),
            "index missing {page}"
        );
    }
    assert!(index.contains("## Which function do I need?"));
    for synonym in [
        "drag coefficient",
        "terminal",
        "relaxation",
        "voidage",
        "pressure drop",
        "fluidization",
    ] {
        assert!(index.contains(synonym), "question map missing {synonym}");
    }
}

#[test]
fn guide_packed_bed_pressure_drop_block_1() {
    use ricemath_fluid_particles::{
        Error, ergun_pressure_gradient, ergun_superficial_velocity,
        kozeny_carman_pressure_gradient, kta_pressure_gradient,
    };
    use std::io::Write;
    let diameter = 0.002_f64; // particle diameter, m
    let voidage = 0.4; // fluid volume fraction, dimensionless
    let velocity = 0.001; // superficial velocity, m/s
    let density = 1000.0; // fluid density, kg/m^3
    let mu = 1e-3; // dynamic viscosity, Pa s
    let gradient = ergun_pressure_gradient(diameter, voidage, velocity, density, mu).unwrap();
    let recovered = ergun_superficial_velocity(diameter, voidage, gradient, density, mu).unwrap();
    let kta = kta_pressure_gradient(diameter, voidage, velocity, density, mu).unwrap();
    let kozeny = kozeny_carman_pressure_gradient(diameter, voidage, velocity, density, mu).unwrap();
    writeln!(
        std::io::stdout(),
        "Ergun = {gradient} Pa/m; KTA = {kta} Pa/m; Kozeny-Carman = {kozeny} Pa/m"
    )
    .unwrap();
    assert!((recovered - velocity).abs() <= 16.0 * f64::EPSILON * velocity);
    assert_eq!(
        ergun_superficial_velocity(diameter, voidage, 0.0, density, mu),
        Ok(0.0)
    );
    assert!(matches!(
        kta_pressure_gradient(diameter, voidage, 0.0, density, mu),
        Err(Error::OutOfRange { .. })
    ));
}

#[test]
fn guide_minimum_fluidization_reynolds_number_block_1() {
    use ricemath_fluid_particles::{
        Error, archimedes_number, chitester_minimum_fluidization_reynolds,
        ergun_minimum_fluidization_reynolds, grace_minimum_fluidization_reynolds,
        wen_yu_minimum_fluidization_reynolds,
    };
    use std::io::Write;
    let diameter = 1e-4_f64; // particle diameter, m
    let particle_density = 2650.0; // kg/m^3
    let fluid_density = 1000.0; // kg/m^3
    let mu = 1e-3; // dynamic viscosity, Pa s
    let gravity = 9.80665; // m/s^2
    let ar = archimedes_number(diameter, particle_density, fluid_density, mu, gravity).unwrap();
    let re = wen_yu_minimum_fluidization_reynolds(ar).unwrap();
    let velocity = re * mu / (fluid_density * diameter); // m/s
    let ergun = ergun_minimum_fluidization_reynolds(ar, 0.4, 1.0).unwrap(); // voidage, sphericity
    let chitester = chitester_minimum_fluidization_reynolds(ar).unwrap();
    let grace = grace_minimum_fluidization_reynolds(ar).unwrap();
    writeln!(
        std::io::stdout(),
        "Wen-Yu: Re_mf = {re}, U_mf = {velocity} m/s; other Re_mf: {ergun}, {chitester}, {grace}"
    )
    .unwrap();
    assert!(velocity.is_finite() && velocity > 0.0);
    assert!(ergun > 0.0 && chitester > 0.0 && grace > 0.0);
    assert_eq!(wen_yu_minimum_fluidization_reynolds(0.0_f64), Ok(0.0));
    assert!(matches!(
        ergun_minimum_fluidization_reynolds(ar, 1.0, 1.0),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn public_numerical_functions_have_precision_and_compiled_examples() {
    // Given public numerical functions, when audited, then each states precision and has a doctest.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    let mut constants = 0;
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let mut docs = String::new();
        for line in source.lines() {
            if let Some(doc) = line.strip_prefix("///") {
                docs.push_str(doc);
                docs.push('\n');
            } else if line.starts_with("pub fn ") {
                count += 1;
                // The gate's check_fn_docs.py already checks the standard documentation sections.
                assert!(
                    docs.contains("Precision:"),
                    "{line}: missing precision policy"
                );
                assert!(docs.contains("```\n"), "{line}: missing doctest");
                docs.clear();
            } else if line.starts_with("pub const ") && line.contains(": f64") {
                constants += 1;
                assert!(docs.contains("Dimensionless `f64` value"), "{line}");
                let name = line
                    .split_whitespace()
                    .nth(2)
                    .unwrap()
                    .trim_end_matches(':');
                assert!(include_str!("doc_examples.rs").contains(&format!("::{name},")));
                docs.clear();
            } else if !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
    assert_eq!(count, 232);
    assert_eq!(constants, 31);
}

#[test]
fn public_numerical_constants_have_documented_units_and_examples() {
    // Given numerical constants, when read as f64 values, then they are finite dimensionless parameters.
    use ricemath_fluid_particles::{
        drag_basic, drag_curve, drag_shape, drag_simple, numbers, packed_bed,
    };
    let constants = [
        drag_basic::STOKES_RE_MAX,
        drag_basic::OSEEN_RE_MAX,
        drag_basic::SCHILLER_NAUMANN_RE_MAX,
        drag_curve::CLIFT_GAUVIN_RE_MAX,
        drag_curve::HAIDER_LEVENSPIEL_RE_MAX,
        drag_curve::MORRISON_RE_MAX,
        drag_curve::ALMEDEIJ_RE_MAX,
        drag_curve::CEYLAN_RE_MIN,
        drag_curve::CEYLAN_RE_MAX,
        drag_shape::HAIDER_LEVENSPIEL_SHAPE_RE_MAX,
        drag_shape::HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN,
        drag_shape::GANSER_RE_MAX,
        drag_shape::GANSER_SPHERICITY_MIN,
        drag_shape::HOLZER_SOMMERFELD_RE_MAX,
        drag_shape::TRAN_CONG_RE_MAX,
        drag_simple::CHENG_RE_MAX,
        drag_simple::KHAN_RICHARDSON_RE_MAX,
        drag_simple::SWAMEE_OJHA_RE_MAX,
        drag_simple::ROUSE_RE_MAX,
        drag_simple::ENGELUND_HANSEN_RE_MAX,
        drag_simple::GRAF_RE_MAX,
        drag_simple::MIKHAILOV_FREIRE_RE_MAX,
        numbers::FERGUSON_CHURCH_C1,
        numbers::FERGUSON_CHURCH_C2_SMOOTH,
        numbers::FERGUSON_CHURCH_C2_NATURAL,
        numbers::FERGUSON_CHURCH_C2_ANGULAR,
        packed_bed::KTA_VOIDAGE_MIN,
        packed_bed::KTA_VOIDAGE_MAX,
        packed_bed::KTA_RE_MIN,
        packed_bed::KTA_RE_MAX,
        packed_bed::KOZENY_CARMAN_RE_MAX,
    ];
    assert!(
        constants
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
    );
}

#[test]
fn readme_examples_print_the_block_after_them() {
    // Given each README example, when it runs, then it prints the text block that follows it.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    // Collect the fenced blocks: (language, body without the indent).
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut open: Option<(String, usize, String)> = None;
    for line in readme.lines() {
        let trimmed = line.trim_start();
        if let Some((lang, indent, body)) = open.as_mut() {
            if trimmed == "```" {
                blocks.push((lang.clone(), body.trim_end().to_string()));
                open = None;
            } else {
                body.push_str(line.get(*indent..).unwrap_or(""));
                body.push('\n');
            }
        } else if let Some(lang) = trimmed.strip_prefix("```") {
            open = Some((lang.to_string(), line.len() - trimmed.len(), String::new()));
        }
    }
    let mut examples = Vec::new();
    for pair in blocks.windows(2) {
        if pair[0].0 == "rust" && pair[1].0 == "text" {
            examples.push((pair[0].1.clone(), pair[1].1.clone()));
        }
    }
    // Quick start (2), Number types (1) and one example for each of the 36 functions.
    assert!(examples.len() >= 39, "found {} examples", examples.len());
    let mut main = String::new();
    for (i, (code, _)) in examples.iter().enumerate() {
        let _ = writeln!(main, "fn ex{i}() {{\n{code}\n}}");
    }
    main.push_str("fn main() {\n");
    for i in 0..examples.len() {
        let _ = write!(main, "    println!(\"=== {i}\");\n    ex{i}();\n");
    }
    main.push_str("}\n");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme_examples");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"readme-examples\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
             [dependencies]\nricemath-fluid-particles = {{ path = {:?} }}\n\
             [patch.crates-io]\nricemath-core = {{ path = {:?} }}\n[workspace]\n",
            root.display().to_string(),
            root.join("vendor/generated/num-core").display().to_string()
        ),
    )
    .unwrap();
    std::fs::copy(root.join("Cargo.lock"), dir.join("Cargo.lock")).unwrap();
    std::fs::write(dir.join("src/main.rs"), main).unwrap();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let run = std::process::Command::new(cargo)
        .args(["run", "--offline", "--quiet"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "the examples failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap();
    let outputs: Vec<&str> = stdout.split("=== ").skip(1).collect();
    assert_eq!(outputs.len(), examples.len());
    for (i, (output, (code, expected))) in outputs.iter().zip(&examples).enumerate() {
        let printed = output.split_once('\n').unwrap().1.trim_end();
        assert_eq!(
            printed,
            expected.as_str(),
            "example {i} prints another result:\n{code}"
        );
    }
}
