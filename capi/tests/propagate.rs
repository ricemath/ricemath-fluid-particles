//! Given the C propagation exports, these checks replay the reference, build the C99 and C++ tests,
//! and compare the headers and the exported symbols.
use ricemath_fluid_particles_capi::uncertain as u;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

type Replay = fn(&[f64], &[f64]) -> Option<(u64, f64, Vec<f64>)>;

fn near(actual: f64, expected: f64, scale: f64) -> bool {
    (actual - expected).abs() <= 1e-9 * expected.abs() + 1e-12 * scale
}

fn coerce(f: Replay) -> Replay {
    f
}

macro_rules! table {
    ($($c:ident, $core:path, $n:literal;)*) => {
        fn replay_table() -> Vec<(&'static str, Replay)> {
            vec![$((
                stringify!($core),
                coerce(|x: &[f64], s: &[f64]| -> Option<(u64, f64, Vec<f64>)> {
                    let xs: [f64; $n] = x.try_into().ok()?;
                    let ss: [f64; $n] = s.try_into().ok()?;
                    let expected = $core(xs, ss, None).ok()?;
                    let mut out = u::RmMeasuredOut { value: 0.0, std_dev: 0.0, note: 0 };
                    let mut g = [0.0_f64; $n];
                    // SAFETY: every pointer is valid for the counts the export reads or writes.
                    let st = unsafe { u::$c(xs.as_ptr(), ss.as_ptr(), core::ptr::null(), &mut out, g.as_mut_ptr(), core::ptr::null_mut()) };
                    assert_eq!(st, 0);
                    assert_eq!(out.value.to_bits(), expected.output.value.to_bits());
                    assert_eq!(out.std_dev.to_bits(), expected.output.std_dev.to_bits());
                    Some((out.value.to_bits(), out.std_dev, g.to_vec()))
                }),
            ),)*]
        }
    };
}

table! {
    rm_fluidparticles_particle_reynolds_number_propagate, ricemath_fluid_particles::numbers::particle_reynolds_number_propagate, 4;
    rm_fluidparticles_packed_bed_reynolds_number_propagate, ricemath_fluid_particles::numbers::packed_bed_reynolds_number_propagate, 5;
    rm_fluidparticles_archimedes_number_propagate, ricemath_fluid_particles::numbers::archimedes_number_propagate, 5;
    rm_fluidparticles_stokes_drag_coefficient_propagate, ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_propagate, 1;
    rm_fluidparticles_oseen_drag_coefficient_propagate, ricemath_fluid_particles::drag_basic::oseen_drag_coefficient_propagate, 1;
    rm_fluidparticles_schiller_naumann_drag_coefficient_propagate, ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient_propagate, 1;
    rm_fluidparticles_clift_gauvin_drag_coefficient_propagate, ricemath_fluid_particles::drag_curve::clift_gauvin_drag_coefficient_propagate, 1;
    rm_fluidparticles_haider_levenspiel_drag_coefficient_propagate, ricemath_fluid_particles::drag_curve::haider_levenspiel_drag_coefficient_propagate, 1;
    rm_fluidparticles_morrison_drag_coefficient_propagate, ricemath_fluid_particles::drag_curve::morrison_drag_coefficient_propagate, 1;
    rm_fluidparticles_almedeij_drag_coefficient_propagate, ricemath_fluid_particles::drag_curve::almedeij_drag_coefficient_propagate, 1;
    rm_fluidparticles_ceylan_drag_coefficient_propagate, ricemath_fluid_particles::drag_curve::ceylan_drag_coefficient_propagate, 1;
    rm_fluidparticles_cheng_drag_coefficient_propagate, ricemath_fluid_particles::drag_simple::cheng_drag_coefficient_propagate, 1;
    rm_fluidparticles_khan_richardson_drag_coefficient_propagate, ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient_propagate, 1;
    rm_fluidparticles_swamee_ojha_drag_coefficient_propagate, ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient_propagate, 1;
    rm_fluidparticles_rouse_drag_coefficient_propagate, ricemath_fluid_particles::drag_simple::rouse_drag_coefficient_propagate, 1;
    rm_fluidparticles_engelund_hansen_drag_coefficient_propagate, ricemath_fluid_particles::drag_simple::engelund_hansen_drag_coefficient_propagate, 1;
    rm_fluidparticles_graf_drag_coefficient_propagate, ricemath_fluid_particles::drag_simple::graf_drag_coefficient_propagate, 1;
    rm_fluidparticles_mikhailov_freire_drag_coefficient_propagate, ricemath_fluid_particles::drag_simple::mikhailov_freire_drag_coefficient_propagate, 1;
    rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_propagate, ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient_propagate, 2;
    rm_fluidparticles_ganser_drag_coefficient_propagate, ricemath_fluid_particles::drag_shape::ganser_drag_coefficient_propagate, 2;
    rm_fluidparticles_ergun_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds_propagate, 3;
    rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds_propagate, 1;
    rm_fluidparticles_chitester_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds_propagate, 1;
    rm_fluidparticles_grace_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds_propagate, 1;
    rm_fluidparticles_wen_yu_voidage_inertial_propagate, ricemath_fluid_particles::fluidization::wen_yu_voidage_inertial_propagate, 1;
    rm_fluidparticles_wen_yu_voidage_viscous_propagate, ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous_propagate, 1;
    rm_fluidparticles_richardson_zaki_exponent_propagate, ricemath_fluid_particles::hindered::richardson_zaki_exponent_propagate, 2;
    rm_fluidparticles_garside_al_dibouni_exponent_propagate, ricemath_fluid_particles::hindered::garside_al_dibouni_exponent_propagate, 1;
    rm_fluidparticles_rowe_exponent_propagate, ricemath_fluid_particles::hindered::rowe_exponent_propagate, 1;
    rm_fluidparticles_hindered_settling_velocity_propagate, ricemath_fluid_particles::hindered::hindered_settling_velocity_propagate, 3;
    rm_fluidparticles_expanded_bed_voidage_propagate, ricemath_fluid_particles::hindered::expanded_bed_voidage_propagate, 3;
    rm_fluidparticles_ergun_pressure_gradient_propagate, ricemath_fluid_particles::packed_bed::ergun_pressure_gradient_propagate, 5;
    rm_fluidparticles_kta_pressure_gradient_propagate, ricemath_fluid_particles::packed_bed::kta_pressure_gradient_propagate, 5;
    rm_fluidparticles_kozeny_carman_pressure_gradient_propagate, ricemath_fluid_particles::packed_bed::kozeny_carman_pressure_gradient_propagate, 5;
    rm_fluidparticles_ergun_superficial_velocity_propagate, ricemath_fluid_particles::packed_bed::ergun_superficial_velocity_propagate, 5;
    rm_fluidparticles_stokes_relaxation_time_propagate, ricemath_fluid_particles::transient::stokes_relaxation_time_propagate, 3;
    rm_fluidparticles_stokes_transient_velocity_propagate, ricemath_fluid_particles::transient::stokes_transient_velocity_propagate, 4;
    rm_fluidparticles_stokes_transient_distance_propagate, ricemath_fluid_particles::transient::stokes_transient_distance_propagate, 4;
    rm_fluidparticles_stokes_terminal_velocity_propagate, ricemath_fluid_particles::terminal::stokes_terminal_velocity_propagate, 5;
    rm_fluidparticles_fluidized_bed_pressure_drop_propagate, ricemath_fluid_particles::fluidization::fluidized_bed_pressure_drop_propagate, 5;
    rm_fluidparticles_bed_height_at_voidage_propagate, ricemath_fluid_particles::fluidization::bed_height_at_voidage_propagate, 3;
    rm_fluidparticles_richardson_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds_propagate, 1;
    rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds_propagate, 1;
    rm_fluidparticles_babu_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds_propagate, 1;
    rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_propagate, ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds_propagate, 1;
    rm_fluidparticles_francis_wall_factor_propagate, ricemath_fluid_particles::hindered::francis_wall_factor_propagate, 1;
    rm_fluidparticles_haberman_sayre_wall_factor_propagate, ricemath_fluid_particles::hindered::haberman_sayre_wall_factor_propagate, 1;
    rm_fluidparticles_munroe_wall_factor_propagate, ricemath_fluid_particles::hindered::munroe_wall_factor_propagate, 1;
    rm_fluidparticles_di_felice_wall_factor_propagate, ricemath_fluid_particles::hindered::di_felice_wall_factor_propagate, 2;
    rm_fluidparticles_dimensionless_diameter_propagate, ricemath_fluid_particles::numbers::dimensionless_diameter_propagate, 5;
    rm_fluidparticles_dimensionless_velocity_propagate, ricemath_fluid_particles::numbers::dimensionless_velocity_propagate, 5;
    rm_fluidparticles_stokes_number_propagate, ricemath_fluid_particles::numbers::stokes_number_propagate, 5;
    rm_fluidparticles_ferguson_church_dimensionless_velocity_propagate, ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity_propagate, 3;
    rm_fluidparticles_hadamard_rybczynski_factor_propagate, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor_propagate, 1;
    rm_fluidparticles_hadamard_rybczynski_drag_coefficient_propagate, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient_propagate, 2;
    rm_fluidparticles_hadamard_rybczynski_terminal_velocity_propagate, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity_propagate, 6;
    rm_fluidparticles_holzer_sommerfeld_drag_coefficient_propagate, ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient_propagate, 3;
    rm_fluidparticles_tran_cong_drag_coefficient_propagate, ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient_propagate, 3;
    rm_fluidparticles_power_law_particle_reynolds_number_propagate, ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number_propagate, 5;
    rm_fluidparticles_power_law_drag_coefficient_amu_propagate, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu_propagate, 2;
    rm_fluidparticles_power_law_drag_coefficient_kmy_propagate, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy_propagate, 2;
    rm_fluidparticles_power_law_terminal_velocity_amu_propagate, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu_propagate, 6;
    rm_fluidparticles_power_law_terminal_velocity_kmy_propagate, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy_propagate, 6;
    rm_fluidparticles_gravity_yield_number_propagate, ricemath_fluid_particles::non_newtonian::gravity_yield_number_propagate, 5;
    rm_fluidparticles_eotvos_number_propagate, ricemath_fluid_particles::fluid_particle::eotvos_number_propagate, 5;
    rm_fluidparticles_morton_number_propagate, ricemath_fluid_particles::fluid_particle::morton_number_propagate, 5;
    rm_fluidparticles_mendelson_bubble_velocity_propagate, ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity_propagate, 4;
    rm_fluidparticles_davies_taylor_bubble_velocity_propagate, ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity_propagate, 2;
    rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_propagate, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean_propagate, 2;
    rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_propagate, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated_propagate, 2;
    rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_propagate, ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber_propagate, 1;
    rm_fluidparticles_grace_terminal_velocity_propagate, ricemath_fluid_particles::fluid_particle::grace_terminal_velocity_propagate, 6;
    rm_fluidparticles_random_bed_voidage_jeschar_propagate, ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar_propagate, 1;
    rm_fluidparticles_random_bed_voidage_dixon_propagate, ricemath_fluid_particles::random_bed::random_bed_voidage_dixon_propagate, 1;
}

fn numbers(cell: &str) -> Vec<f64> {
    cell.split(',')
        .map(|v| v.parse().unwrap_or(f64::NAN))
        .collect()
}

#[test]
fn propagation_reference_replay() {
    // Given the reference rows, when each is replayed through the C export, then nominal bits equal the Rust result and gradients agree.
    let text = std::fs::read_to_string(root().join("tests/data/uncertain_reference.tsv")).unwrap();
    let table = replay_table();
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        let Some(base) = cells[0].strip_suffix("_propagate") else {
            continue;
        };
        let Some((_, run)) = table
            .iter()
            .find(|(p, _)| p.rsplit("::").next() == Some(cells[0]))
        else {
            continue;
        };
        let (x, s) = (numbers(cells[1]), numbers(cells[2]));
        let (_, sd, grad) = run(&x, &s).expect(base);
        let expected = numbers(cells[4]);
        let scale = expected.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        assert_eq!(grad.len(), expected.len());
        for (g, e) in grad.iter().zip(&expected) {
            assert!(near(*g, *e, scale), "{base}: gradient {g:e} vs {e:e}");
        }
        assert!(near(sd, cells[5].parse().unwrap(), 0.0), "{base}: std_dev");
        seen.insert(base.to_string());
    }
    assert!(seen.len() >= 70, "replayed {} functions", seen.len());
}

fn build_library(root: &Path) -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--offline", "--locked", "--manifest-path"])
        .arg(root.join("capi/Cargo.toml"))
        .status();
    assert!(status.is_ok_and(|s| s.success()));
    let target =
        std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root.join("target"), PathBuf::from);
    target.join("debug/libricemath_fluid_particles_capi.a")
}

fn run(cmd: &mut Command) -> String {
    let res = cmd.output();
    assert!(res.is_ok(), "command did not start");
    let out = res.unwrap_or_else(|_| std::process::Output {
        status: std::process::ExitStatus::default(),
        stdout: Vec::new(),
        stderr: Vec::new(),
    });
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_cpp_layouts_and_propagation() {
    // Given both headers, when C99 and C++ programs compile in both include orders, then the layouts are frozen; the C99 propagation program passes.
    let root = root();
    let lib = build_library(&root);
    if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
        return;
    }
    let dir = root.join("target/capi-propagate");
    std::fs::create_dir_all(&dir).unwrap();
    let inc = [
        ("-I", root.join("capi/include")),
        ("-I", root.join("capi/tests")),
    ];
    for (order, define) in [("a", "-DUNUSED"), ("b", "-DOTHER_FIRST")] {
        for compiler in ["cc", "c++"] {
            let exe = dir.join(format!("types_{compiler}_{order}"));
            let mut cmd = Command::new(compiler);
            if compiler == "cc" {
                cmd.args(["-std=c99", "-pedantic"]);
            } else {
                cmd.args(["-x", "c++"]);
            }
            cmd.args(["-Wall", "-Wextra", "-Werror", define]);
            for (flag, path) in &inc {
                cmd.arg(flag).arg(path);
            }
            run(cmd
                .arg(root.join("capi/tests/propagate_types.c"))
                .arg("-o")
                .arg(&exe));
        }
    }
    let exe = dir.join("propagate");
    let mut cmd = Command::new("cc");
    cmd.args(["-std=c99", "-pedantic", "-Wall", "-Wextra", "-Werror", "-I"])
        .arg(root.join("capi/include"));
    run(cmd
        .arg(root.join("capi/tests/propagate.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe));
    assert!(run(&mut Command::new(&exe)).contains("propagate: ok"));
}

#[cfg(unix)]
#[test]
fn plain_header_unchanged_and_symbols_exported() {
    // Given the headers and the library, when they are compared, then the plain header is generated, new errors are distinct and every declared symbol is exported.
    let root = root();
    let plain =
        std::fs::read_to_string(root.join("capi/include/ricemath_fluidparticles.h")).unwrap();
    assert!(!plain.contains("propagate") && !plain.contains("rm_measured"));
    assert!(plain.contains("#define RM_FLUIDPARTICLES_UNKNOWN_ERROR 7 "));
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_fluid_particles_uncertain.h"))
            .unwrap();
    let codes = [
        u::RM_FLUIDPARTICLES_BAD_STD_DEV,
        u::RM_FLUIDPARTICLES_BAD_CORRELATION,
        u::RM_FLUIDPARTICLES_UNAVAILABLE,
    ];
    assert_eq!(codes, [8, 9, 10]);
    let lib = build_library(&root);
    if !tool_present("python3", "--version") || !tool_present("nm", "--version") {
        return;
    }
    run(Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(&root));
    run(Command::new("python3")
        .args(["-I", "tools/gen_capi_uncertain.py", "--check"])
        .current_dir(&root));
    let symbols = run(Command::new("nm").arg("-g").arg("--defined-only").arg(&lib));
    let exported: std::collections::BTreeSet<&str> = symbols
        .lines()
        .filter_map(|l| l.split_whitespace().last())
        .collect();
    let mut declared = 0;
    for name in header
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| {
            w.starts_with("rm_fluidparticles_")
                && (w.contains("_propagate") || w.ends_with("note_text"))
        })
    {
        assert!(exported.contains(name), "{name} is not exported");
        declared += 1;
    }
    assert!(declared >= 148, "declared {declared}");
}
