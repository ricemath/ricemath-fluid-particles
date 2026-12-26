//! Given the measured C exports, these checks replay the reference in both precisions, compare
//! with the core calls and build and run the C99 measured test.
use ricemath_fluid_particles::Float;
use ricemath_fluid_particles::uncertain::Measured;
use ricemath_fluid_particles_capi::uncertain as u;
use ricemath_fluid_particles_capi::uncertain::{RmMeasured, RmMeasuredOut};
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn numbers(cell: &str) -> Vec<f64> {
    cell.split(',')
        .map(|x| {
            let v = x.trim().parse::<f64>();
            assert!(v.is_ok(), "bad number {x}");
            v.unwrap_or(f64::NAN)
        })
        .collect()
}

fn near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-9 * expected.abs() + 1e-300
}

/// Replays one export in both precisions: the standard deviation at f64, or `None` if the core errs.
type Replay = fn(&[f64], &[f64]) -> Option<f64>;

fn coerce(f: Replay) -> Replay {
    f
}

macro_rules! replay_one {
    ($name:ident, $core:path, $ty:ty, $x:ident, $s:ident, [$($i:tt),+]) => {{
        let expected = $core($(Measured::new(<$ty as Float>::from_f64($x[$i]), <$ty as Float>::from_f64($s[$i])).unwrap()),+);
        let mut out = RmMeasuredOut::<$ty> { value: 0.0, std_dev: 0.0, note: -1 };
        // SAFETY: `out` is valid for one write and the detail pointer is null.
        let status = unsafe {
            u::$name($(RmMeasured::<$ty> { value: <$ty as Float>::from_f64($x[$i]), std_dev: <$ty as Float>::from_f64($s[$i]) }),+, &mut out, core::ptr::null_mut())
        };
        match expected {
            Ok(e) => {
                assert_eq!(status, 0, "{}", stringify!($name));
                assert_eq!(out.value.to_bits(), e.value.to_bits(), "{}", stringify!($name));
                assert_eq!(out.std_dev.to_bits(), e.std_dev.to_bits(), "{}", stringify!($name));
                assert_eq!(out.note == 0, e.warning.is_none(), "{}", stringify!($name));
                Some(out.std_dev.to_f64())
            }
            Err(_) => {
                assert_ne!(status, 0, "{}", stringify!($name));
                assert_eq!(out.note, -1, "output unchanged");
                None
            }
        }
    }};
}

macro_rules! table {
    ($($c64:ident, $c32:ident, $core:path, $idx:tt;)*) => {
        fn replay_table() -> Vec<(&'static str, Replay)> {
            vec![$((
                stringify!($core),
                coerce(|x: &[f64], s: &[f64]| -> Option<f64> {
                    let wide = replay_one!($c64, $core, f64, x, s, $idx);
                    let _ = replay_one!($c32, $core, f32, x, s, $idx);
                    wide
                }),
            ),)*]
        }
    };
}

table! {
    rm_fluidparticles_particle_reynolds_number_u, rm_fluidparticles_particle_reynolds_number_f32_u, ricemath_fluid_particles::numbers::particle_reynolds_number_u, [0, 1, 2, 3];
    rm_fluidparticles_packed_bed_reynolds_number_u, rm_fluidparticles_packed_bed_reynolds_number_f32_u, ricemath_fluid_particles::numbers::packed_bed_reynolds_number_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_archimedes_number_u, rm_fluidparticles_archimedes_number_f32_u, ricemath_fluid_particles::numbers::archimedes_number_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_stokes_drag_coefficient_u, rm_fluidparticles_stokes_drag_coefficient_f32_u, ricemath_fluid_particles::drag_basic::stokes_drag_coefficient_u, [0];
    rm_fluidparticles_oseen_drag_coefficient_u, rm_fluidparticles_oseen_drag_coefficient_f32_u, ricemath_fluid_particles::drag_basic::oseen_drag_coefficient_u, [0];
    rm_fluidparticles_schiller_naumann_drag_coefficient_u, rm_fluidparticles_schiller_naumann_drag_coefficient_f32_u, ricemath_fluid_particles::drag_basic::schiller_naumann_drag_coefficient_u, [0];
    rm_fluidparticles_clift_gauvin_drag_coefficient_u, rm_fluidparticles_clift_gauvin_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::clift_gauvin_drag_coefficient_u, [0];
    rm_fluidparticles_haider_levenspiel_drag_coefficient_u, rm_fluidparticles_haider_levenspiel_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::haider_levenspiel_drag_coefficient_u, [0];
    rm_fluidparticles_morrison_drag_coefficient_u, rm_fluidparticles_morrison_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::morrison_drag_coefficient_u, [0];
    rm_fluidparticles_almedeij_drag_coefficient_u, rm_fluidparticles_almedeij_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::almedeij_drag_coefficient_u, [0];
    rm_fluidparticles_ceylan_drag_coefficient_u, rm_fluidparticles_ceylan_drag_coefficient_f32_u, ricemath_fluid_particles::drag_curve::ceylan_drag_coefficient_u, [0];
    rm_fluidparticles_cheng_drag_coefficient_u, rm_fluidparticles_cheng_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::cheng_drag_coefficient_u, [0];
    rm_fluidparticles_khan_richardson_drag_coefficient_u, rm_fluidparticles_khan_richardson_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::khan_richardson_drag_coefficient_u, [0];
    rm_fluidparticles_swamee_ojha_drag_coefficient_u, rm_fluidparticles_swamee_ojha_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::swamee_ojha_drag_coefficient_u, [0];
    rm_fluidparticles_rouse_drag_coefficient_u, rm_fluidparticles_rouse_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::rouse_drag_coefficient_u, [0];
    rm_fluidparticles_engelund_hansen_drag_coefficient_u, rm_fluidparticles_engelund_hansen_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::engelund_hansen_drag_coefficient_u, [0];
    rm_fluidparticles_graf_drag_coefficient_u, rm_fluidparticles_graf_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::graf_drag_coefficient_u, [0];
    rm_fluidparticles_mikhailov_freire_drag_coefficient_u, rm_fluidparticles_mikhailov_freire_drag_coefficient_f32_u, ricemath_fluid_particles::drag_simple::mikhailov_freire_drag_coefficient_u, [0];
    rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_u, rm_fluidparticles_haider_levenspiel_shape_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::haider_levenspiel_shape_drag_coefficient_u, [0, 1];
    rm_fluidparticles_ganser_drag_coefficient_u, rm_fluidparticles_ganser_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::ganser_drag_coefficient_u, [0, 1];
    rm_fluidparticles_ergun_minimum_fluidization_reynolds_u, rm_fluidparticles_ergun_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::ergun_minimum_fluidization_reynolds_u, [0, 1, 2];
    rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_u, rm_fluidparticles_wen_yu_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::wen_yu_minimum_fluidization_reynolds_u, [0];
    rm_fluidparticles_chitester_minimum_fluidization_reynolds_u, rm_fluidparticles_chitester_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::chitester_minimum_fluidization_reynolds_u, [0];
    rm_fluidparticles_grace_minimum_fluidization_reynolds_u, rm_fluidparticles_grace_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::grace_minimum_fluidization_reynolds_u, [0];
    rm_fluidparticles_wen_yu_voidage_inertial_u, rm_fluidparticles_wen_yu_voidage_inertial_f32_u, ricemath_fluid_particles::fluidization::wen_yu_voidage_inertial_u, [0];
    rm_fluidparticles_wen_yu_voidage_viscous_u, rm_fluidparticles_wen_yu_voidage_viscous_f32_u, ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous_u, [0];
    rm_fluidparticles_richardson_zaki_exponent_u, rm_fluidparticles_richardson_zaki_exponent_f32_u, ricemath_fluid_particles::hindered::richardson_zaki_exponent_u, [0, 1];
    rm_fluidparticles_garside_al_dibouni_exponent_u, rm_fluidparticles_garside_al_dibouni_exponent_f32_u, ricemath_fluid_particles::hindered::garside_al_dibouni_exponent_u, [0];
    rm_fluidparticles_rowe_exponent_u, rm_fluidparticles_rowe_exponent_f32_u, ricemath_fluid_particles::hindered::rowe_exponent_u, [0];
    rm_fluidparticles_hindered_settling_velocity_u, rm_fluidparticles_hindered_settling_velocity_f32_u, ricemath_fluid_particles::hindered::hindered_settling_velocity_u, [0, 1, 2];
    rm_fluidparticles_expanded_bed_voidage_u, rm_fluidparticles_expanded_bed_voidage_f32_u, ricemath_fluid_particles::hindered::expanded_bed_voidage_u, [0, 1, 2];
    rm_fluidparticles_ergun_pressure_gradient_u, rm_fluidparticles_ergun_pressure_gradient_f32_u, ricemath_fluid_particles::packed_bed::ergun_pressure_gradient_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_kta_pressure_gradient_u, rm_fluidparticles_kta_pressure_gradient_f32_u, ricemath_fluid_particles::packed_bed::kta_pressure_gradient_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_kozeny_carman_pressure_gradient_u, rm_fluidparticles_kozeny_carman_pressure_gradient_f32_u, ricemath_fluid_particles::packed_bed::kozeny_carman_pressure_gradient_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_ergun_superficial_velocity_u, rm_fluidparticles_ergun_superficial_velocity_f32_u, ricemath_fluid_particles::packed_bed::ergun_superficial_velocity_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_stokes_relaxation_time_u, rm_fluidparticles_stokes_relaxation_time_f32_u, ricemath_fluid_particles::transient::stokes_relaxation_time_u, [0, 1, 2];
    rm_fluidparticles_stokes_transient_velocity_u, rm_fluidparticles_stokes_transient_velocity_f32_u, ricemath_fluid_particles::transient::stokes_transient_velocity_u, [0, 1, 2, 3];
    rm_fluidparticles_stokes_transient_distance_u, rm_fluidparticles_stokes_transient_distance_f32_u, ricemath_fluid_particles::transient::stokes_transient_distance_u, [0, 1, 2, 3];
    rm_fluidparticles_stokes_terminal_velocity_u, rm_fluidparticles_stokes_terminal_velocity_f32_u, ricemath_fluid_particles::terminal::stokes_terminal_velocity_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_fluidized_bed_pressure_drop_u, rm_fluidparticles_fluidized_bed_pressure_drop_f32_u, ricemath_fluid_particles::fluidization::fluidized_bed_pressure_drop_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_bed_height_at_voidage_u, rm_fluidparticles_bed_height_at_voidage_f32_u, ricemath_fluid_particles::fluidization::bed_height_at_voidage_u, [0, 1, 2];
    rm_fluidparticles_richardson_minimum_fluidization_reynolds_u, rm_fluidparticles_richardson_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::richardson_minimum_fluidization_reynolds_u, [0];
    rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_u, rm_fluidparticles_saxena_vogel_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::saxena_vogel_minimum_fluidization_reynolds_u, [0];
    rm_fluidparticles_babu_minimum_fluidization_reynolds_u, rm_fluidparticles_babu_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::babu_minimum_fluidization_reynolds_u, [0];
    rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_u, rm_fluidparticles_thonglimp_minimum_fluidization_reynolds_f32_u, ricemath_fluid_particles::fluidization::thonglimp_minimum_fluidization_reynolds_u, [0];
    rm_fluidparticles_francis_wall_factor_u, rm_fluidparticles_francis_wall_factor_f32_u, ricemath_fluid_particles::hindered::francis_wall_factor_u, [0];
    rm_fluidparticles_haberman_sayre_wall_factor_u, rm_fluidparticles_haberman_sayre_wall_factor_f32_u, ricemath_fluid_particles::hindered::haberman_sayre_wall_factor_u, [0];
    rm_fluidparticles_munroe_wall_factor_u, rm_fluidparticles_munroe_wall_factor_f32_u, ricemath_fluid_particles::hindered::munroe_wall_factor_u, [0];
    rm_fluidparticles_di_felice_wall_factor_u, rm_fluidparticles_di_felice_wall_factor_f32_u, ricemath_fluid_particles::hindered::di_felice_wall_factor_u, [0, 1];
    rm_fluidparticles_dimensionless_diameter_u, rm_fluidparticles_dimensionless_diameter_f32_u, ricemath_fluid_particles::numbers::dimensionless_diameter_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_dimensionless_velocity_u, rm_fluidparticles_dimensionless_velocity_f32_u, ricemath_fluid_particles::numbers::dimensionless_velocity_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_stokes_number_u, rm_fluidparticles_stokes_number_f32_u, ricemath_fluid_particles::numbers::stokes_number_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_ferguson_church_dimensionless_velocity_u, rm_fluidparticles_ferguson_church_dimensionless_velocity_f32_u, ricemath_fluid_particles::numbers::ferguson_church_dimensionless_velocity_u, [0, 1, 2];
    rm_fluidparticles_hadamard_rybczynski_factor_u, rm_fluidparticles_hadamard_rybczynski_factor_f32_u, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_factor_u, [0];
    rm_fluidparticles_hadamard_rybczynski_drag_coefficient_u, rm_fluidparticles_hadamard_rybczynski_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_drag_coefficient_u, [0, 1];
    rm_fluidparticles_hadamard_rybczynski_terminal_velocity_u, rm_fluidparticles_hadamard_rybczynski_terminal_velocity_f32_u, ricemath_fluid_particles::drag_shape::hadamard_rybczynski_terminal_velocity_u, [0, 1, 2, 3, 4, 5];
    rm_fluidparticles_holzer_sommerfeld_drag_coefficient_u, rm_fluidparticles_holzer_sommerfeld_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::holzer_sommerfeld_drag_coefficient_u, [0, 1, 2];
    rm_fluidparticles_tran_cong_drag_coefficient_u, rm_fluidparticles_tran_cong_drag_coefficient_f32_u, ricemath_fluid_particles::drag_shape::tran_cong_drag_coefficient_u, [0, 1, 2];
    rm_fluidparticles_power_law_particle_reynolds_number_u, rm_fluidparticles_power_law_particle_reynolds_number_f32_u, ricemath_fluid_particles::non_newtonian::power_law_particle_reynolds_number_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_power_law_drag_coefficient_amu_u, rm_fluidparticles_power_law_drag_coefficient_amu_f32_u, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_amu_u, [0, 1];
    rm_fluidparticles_power_law_drag_coefficient_kmy_u, rm_fluidparticles_power_law_drag_coefficient_kmy_f32_u, ricemath_fluid_particles::non_newtonian::power_law_drag_coefficient_kmy_u, [0, 1];
    rm_fluidparticles_power_law_terminal_velocity_amu_u, rm_fluidparticles_power_law_terminal_velocity_amu_f32_u, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_amu_u, [0, 1, 2, 3, 4, 5];
    rm_fluidparticles_power_law_terminal_velocity_kmy_u, rm_fluidparticles_power_law_terminal_velocity_kmy_f32_u, ricemath_fluid_particles::non_newtonian::power_law_terminal_velocity_kmy_u, [0, 1, 2, 3, 4, 5];
    rm_fluidparticles_gravity_yield_number_u, rm_fluidparticles_gravity_yield_number_f32_u, ricemath_fluid_particles::non_newtonian::gravity_yield_number_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_eotvos_number_u, rm_fluidparticles_eotvos_number_f32_u, ricemath_fluid_particles::fluid_particle::eotvos_number_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_morton_number_u, rm_fluidparticles_morton_number_f32_u, ricemath_fluid_particles::fluid_particle::morton_number_u, [0, 1, 2, 3, 4];
    rm_fluidparticles_mendelson_bubble_velocity_u, rm_fluidparticles_mendelson_bubble_velocity_f32_u, ricemath_fluid_particles::fluid_particle::mendelson_bubble_velocity_u, [0, 1, 2, 3];
    rm_fluidparticles_davies_taylor_bubble_velocity_u, rm_fluidparticles_davies_taylor_bubble_velocity_f32_u, ricemath_fluid_particles::fluid_particle::davies_taylor_bubble_velocity_u, [0, 1];
    rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_u, rm_fluidparticles_bubble_drag_coefficient_tomiyama_clean_f32_u, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_clean_u, [0, 1];
    rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_u, rm_fluidparticles_bubble_drag_coefficient_tomiyama_contaminated_f32_u, ricemath_fluid_particles::fluid_particle::bubble_drag_coefficient_tomiyama_contaminated_u, [0, 1];
    rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_u, rm_fluidparticles_distorted_drag_coefficient_ishii_zuber_f32_u, ricemath_fluid_particles::fluid_particle::distorted_drag_coefficient_ishii_zuber_u, [0];
    rm_fluidparticles_grace_terminal_velocity_u, rm_fluidparticles_grace_terminal_velocity_f32_u, ricemath_fluid_particles::fluid_particle::grace_terminal_velocity_u, [0, 1, 2, 3, 4, 5];
    rm_fluidparticles_random_bed_voidage_jeschar_u, rm_fluidparticles_random_bed_voidage_jeschar_f32_u, ricemath_fluid_particles::random_bed::random_bed_voidage_jeschar_u, [0];
    rm_fluidparticles_random_bed_voidage_dixon_u, rm_fluidparticles_random_bed_voidage_dixon_f32_u, ricemath_fluid_particles::random_bed::random_bed_voidage_dixon_u, [0];
}

#[test]
fn measured_replay_matches_reference_in_both_precisions() {
    // Given the reference table, when each row replays through the measured exports, then the nominal bits match the core and the deviations agree.
    let text = std::fs::read_to_string(root().join("tests/data/uncertain_reference.tsv")).unwrap();
    let table = replay_table();
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        let Some((_, run)) = table
            .iter()
            .find(|(p, _)| p.rsplit("::").next() == Some(cells[0]))
        else {
            continue;
        };
        let (x, s) = (numbers(cells[1]), numbers(cells[2]));
        let sd = run(&x, &s).unwrap_or_else(|| panic!("{} errs", cells[0]));
        assert!(
            near(sd, cells[5].parse().unwrap()),
            "{}: std_dev {sd:e}",
            cells[0]
        );
        seen.insert(cells[0].to_string());
    }
    assert!(seen.len() >= 70, "replayed {} functions", seen.len());
}

fn run(cmd: &mut Command) -> String {
    let out = cmd.output();
    assert!(out.is_ok(), "command did not start");
    let Ok(out) = out else { return String::new() };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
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

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_measured_calls() {
    // Given the optional header and the library, when the C99 program runs, then parity, notes, errors and four threads pass.
    if !tool_present("cc", "--version") {
        return;
    }
    let root = root();
    let lib = build_library(&root);
    let dir = root.join("target/capi-measured");
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("measured");
    let mut cmd = Command::new("cc");
    cmd.args([
        "-std=c99",
        "-pedantic",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-D_POSIX_C_SOURCE=200809L",
        "-I",
    ])
    .arg(root.join("capi/include"));
    run(cmd
        .arg(root.join("capi/tests/measured.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe));
    assert!(run(&mut Command::new(&exe)).contains("measured: ok"));
}

#[cfg(unix)]
#[test]
fn measured_symbols_are_declared_and_exported() {
    // Given the optional header and the library, when they are compared, then every measured declaration is exported and the header is generated.
    let root = root();
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_fluid_particles_uncertain.h"))
            .unwrap();
    let lib = build_library(&root);
    if !tool_present("python3", "--version") || !tool_present("nm", "--version") {
        return;
    }
    run(Command::new("python3")
        .args(["-I", "tools/gen_capi_uncertain.py", "--check"])
        .current_dir(&root));
    // The nm of Xcode (macOS) cannot read some members of the Rust standard library and exits with
    // an error. Its printed lines are still read; each wanted symbol below must be among them.
    let out = Command::new("nm")
        .arg("-g")
        .arg("--defined-only")
        .arg(&lib)
        .output();
    assert!(out.is_ok(), "nm did not start");
    let Ok(out) = out else { return };
    if !out.status.success() {
        eprintln!(
            "nm exited with an error; reading the lines it printed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let symbols = String::from_utf8_lossy(&out.stdout).into_owned();
    let exported: std::collections::BTreeSet<&str> = symbols
        .lines()
        .filter_map(|l| l.split_whitespace().last())
        .collect();
    let mut declared = 0;
    for name in header
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| {
            w.starts_with("rm_fluidparticles_") && (w.ends_with("_u") || w.ends_with("_f32_u"))
        })
    {
        assert!(exported.contains(name), "{name} is not exported");
        declared += 1;
    }
    assert_eq!(declared, 148);
}
