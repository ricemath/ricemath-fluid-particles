//! Given the Fortran foundation, when the generator, the gate, the page check and the fpm tests run, then the
//! binding is generated without drift, the gate requires gfortran, the page is checked and the C fixtures replay.

use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn python(args: &[&str]) -> Option<std::process::Output> {
    if !tool_present("python3", "--version") {
        return None;
    }
    Some(
        Command::new("python3")
            .args(args)
            .output()
            .expect("python3"),
    )
}

// Fortran binding is generated: module, manifest and one specific procedure per C function.
#[test]
fn binding_is_generated_without_drift() {
    if let Some(out) = python(&["-I", "fortran/tools/gen.py", "--check"]) {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    assert!(std::path::Path::new("fortran/fpm.toml").is_file());
    let module = read("fortran/src/ricemath_fluidparticles.f90");
    let header = read("capi/include/ricemath_fluidparticles.h");
    let c_calls = header.matches("rm_fluidparticles_").count();
    assert!(c_calls > 0);
    assert!(module.contains("bind(C"));
    assert!(module.contains("module ricemath_fluidparticles"));
}

// Plain usage comes first: the page before "## Optional uncertainty" and the plain example have no
// uncertainty terms; the later section compares calls, shows note text and says plain calls do not change.
#[test]
fn foundation_has_no_uncertainty_terms() {
    let readme = read("fortran/README.md");
    let split = readme
        .find("## Optional uncertainty")
        .expect("uncertainty section");
    let later = &readme[split..];
    for (f, text) in [
        (
            "fortran/README.md (plain part)",
            readme[..split].to_lowercase(),
        ),
        (
            "fortran/example/example.f90",
            read("fortran/example/example.f90").to_lowercase(),
        ),
    ] {
        for word in ["uncertain", "measured", "std_dev", "propagat"] {
            assert!(!text.contains(word), "{f} has {word}");
        }
    }
    assert!(later.contains("note_text"));
    assert!(later.contains("near_limit"));
    assert!(later.contains("The plain calls do not change"));
    assert!(later.contains("| Call | Result |"));
}

// The measured test is generated from tests/data/uncertain_reference.tsv, not typed by hand.
#[test]
fn measured_test_covers_the_reference_rows() {
    let test = read("fortran/test/uncertain.f90");
    let tsv = read("tests/data/uncertain_reference.tsv");
    let mut checked = 0;
    for line in tsv.lines().filter(|l| l.contains("_propagate\t")) {
        let name = line
            .split('\t')
            .next()
            .unwrap()
            .trim_end_matches("_propagate");
        if test.contains(&format!("\"{name}\"")) {
            checked += 1;
        }
    }
    assert!(checked >= 44, "{checked} functions");
    assert!(test.contains("std_dev"));
    assert!(test.contains("correlation=eye("));
}

// Measured calls match the C reference rows (builds with gfortran alone; skipped without it).
#[test]
fn fortran_measured_calls_match_references() {
    if !tool_present("gfortran", "--version") {
        return;
    }
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-fluid-particles-capi",
        ])
        .status()
        .expect("cargo");
    assert!(build.success());
    let root = std::env::current_dir().expect("cwd");
    let lib = root.join("target/release");
    let dir = root.join("target/fortran-measured");
    std::fs::create_dir_all(&dir).expect("dir");
    let gf = |args: &[&str]| {
        let out = Command::new("gfortran")
            .args(args)
            .output()
            .expect("gfortran");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let d = dir.to_str().unwrap();
    let module = dir.join("module.o");
    gf(&[
        "-std=f2018",
        "-c",
        "fortran/src/ricemath_fluidparticles.f90",
        "-J",
        d,
        "-o",
        module.to_str().unwrap(),
    ]);
    let exe = dir.join("uncertain");
    gf(&[
        "-std=f2018",
        "fortran/test/uncertain.f90",
        module.to_str().unwrap(),
        "-I",
        d,
        "-J",
        d,
        &format!("-L{}", lib.display()),
        "-lricemath_fluid_particles_capi",
        &format!("-Wl,-rpath,{}", lib.display()),
        "-o",
        exe.to_str().unwrap(),
    ]);
    let run = Command::new(&exe).output().expect("run");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("uncertain ok"));
}

// Gate requires and builds Fortran.
#[test]
fn gate_requires_gfortran_without_guard() {
    let gate = read("tools/gate.sh");
    let loop_line = gate
        .lines()
        .find(|l| l.starts_with("for tool in c++ cargo cc"))
        .expect("require_tool loop");
    assert!(loop_line.split_whitespace().any(|w| w == "gfortran"));
    assert!(!gate.contains("have_gfortran"));
    assert!(gate.contains("fpm test --compiler gfortran"));
    assert!(read(".github/workflows/gate-prerequisites.mjs").contains("\"gfortran\","));
    // The shared gate image provides gfortran; the setup installs no tool.
    assert!(!read(".github/workflows/gate-setup.sh").contains("gfortran"));
}

// Fortran page passes the page checks and is no longer under construction.
#[test]
fn fortran_page_is_checked_and_not_under_construction() {
    if let Some(out) = python(&["tools/check_pages.py"]) {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let uc = read("docs/pages/under-construction.md");
    assert!(!uc.contains("## Fortran"));
    assert!(!uc.contains("#fortran"));
    assert!(read("tools/check_pages.py").contains("Fortran|fortran/README.md"));
}

// Plain Fortran calls replay the C fixtures bit for bit (needs fpm and gfortran; skipped without them).
#[test]
fn fortran_calls_replay_c_fixtures() {
    let have = |t: &str| Command::new(t).arg("--version").output().is_ok();
    if !have("fpm") || !have("gfortran") {
        return;
    }
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-fluid-particles-capi",
        ])
        .status()
        .expect("cargo");
    assert!(build.success());
    let root = std::env::current_dir().expect("cwd");
    let lib = root.join("target/release");
    let out = Command::new("fpm")
        .args([
            "test",
            "--compiler",
            "gfortran",
            "--flag",
            "-std=f2018 -Wall -Wextra",
            "--directory",
            "fortran",
        ])
        .arg("--build-dir")
        .arg(root.join("target/fortran"))
        .arg("--link-flag")
        .arg(format!("-L{} -Wl,-rpath,{}", lib.display(), lib.display()))
        .env("LIBRARY_PATH", &lib)
        .env("LD_LIBRARY_PATH", &lib)
        .env("RICEMATH_FLUIDPARTICLES_ROOT", &root)
        .output()
        .expect("fpm");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
