//! Given the Fortran foundation, when the generator, the gate, the page check and the fpm tests run, then the
//! binding is generated without drift, the gate requires gfortran, the page is checked and the C fixtures replay.

use std::process::Command;

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn python(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .args(args)
        .output()
        .expect("python3")
}

// Fortran binding is generated: module, manifest and one specific procedure per C function.
#[test]
fn binding_is_generated_without_drift() {
    let out = python(&["-I", "fortran/tools/gen.py", "--check"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(std::path::Path::new("fortran/fpm.toml").is_file());
    let module = read("fortran/src/ricemath_fluidparticles.f90");
    let header = read("capi/include/ricemath_fluidparticles.h");
    let c_calls = header.matches("rm_fluidparticles_").count();
    assert!(c_calls > 0);
    assert!(module.contains("bind(C"));
    assert!(module.contains("module ricemath_fluidparticles"));
}

// Plain usage only: no measured types or uncertainty terms in this foundation row.
#[test]
fn foundation_has_no_uncertainty_terms() {
    for f in [
        "fortran/src/ricemath_fluidparticles.f90",
        "fortran/README.md",
        "fortran/example/example.f90",
    ] {
        let text = read(f).to_lowercase();
        for word in ["uncertain", "measured", "std_dev", "propagat"] {
            assert!(!text.contains(word), "{f} has {word}");
        }
    }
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
    assert!(read(".github/workflows/gate-setup.sh").contains(" gfortran "));
}

// Fortran page passes the page checks and is no longer under construction.
#[test]
fn fortran_page_is_checked_and_not_under_construction() {
    let out = python(&["tools/check_pages.py"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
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
