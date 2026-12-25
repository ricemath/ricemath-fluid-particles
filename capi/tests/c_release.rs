//! Given the optional uncertainty header, these checks cover the release archive, the page and the example.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_default()
}

fn library() -> PathBuf {
    let built = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-fluid-particles-capi",
        ])
        .current_dir(root())
        .output();
    assert!(
        built.is_ok_and(|o| o.status.success()),
        "library build failed"
    );
    root().join("target/release/libricemath_fluid_particles_capi.a")
}

fn cc(compiler: &str, std: &str, source: &Path, exe: &Path, lib: &Path) -> String {
    let out = Command::new(compiler)
        .args([std, "-Wall", "-Wextra", "-Werror", "-I"])
        .arg(root().join("capi/include"))
        .arg(source)
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(exe)
        .output();
    let Ok(out) = out else {
        return "no compiler".to_string();
    };
    if !out.status.success() {
        return String::from_utf8_lossy(&out.stderr).into_owned();
    }
    match Command::new(exe).output() {
        Ok(r) if r.status.success() => String::from_utf8_lossy(&r.stdout).into_owned(),
        _ => "run failed".to_string(),
    }
}

fn work_dir() -> PathBuf {
    let dir = root().join("target/capi-release");
    assert!(fs::create_dir_all(&dir).is_ok());
    dir
}

const CONSUMER: &str = "#include \"ricemath_fluid_particles_uncertain.h\"\n#include <stdio.h>\nint main(void) {\n    rm_measured_out o = {0.0, 0.0, 0};\n    rm_measured m;\n    m.value = 0.5;\n    m.std_dev = 0.0;\n    if (rm_fluidparticles_stokes_drag_coefficient_u(m, &o, NULL) != 0) { return 1; }\n    (void)printf(\"ok\\n\");\n    return 0;\n}\n";

/// Scenario: Optional header in release archive (workflow and headers).
#[test]
fn workflow_packages_both_headers_and_header_includes_plain() {
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("LIB_HEADER_UNCERTAIN: ricemath_fluid_particles_uncertain.h"));
    assert!(wf.contains("include/$LIB_HEADER_UNCERTAIN"));
    assert!(wf.contains("-std=c99") && wf.contains("c++"));
    let opt = read("capi/include/ricemath_fluid_particles_uncertain.h");
    assert!(opt.contains("#include \"ricemath_fluidparticles.h\""));
    let plain = read("capi/include/ricemath_fluidparticles.h");
    assert!(!plain.contains("rm_measured") && !plain.contains("uncertain"));
}

/// Scenario: Optional header in release archive (C99 and C++ consumers).
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_and_cpp_consumers_compile_with_the_packaged_headers() {
    if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
        return;
    }
    let lib = library();
    let dir = work_dir();
    let src = dir.join("consumer.c");
    assert!(fs::write(&src, CONSUMER).is_ok());
    assert_eq!(cc("cc", "-std=c99", &src, &dir.join("c99"), &lib), "ok\n");
    let cpp = dir.join("consumer.cpp");
    assert!(fs::write(&cpp, CONSUMER).is_ok());
    assert_eq!(
        cc("c++", "-std=c++11", &cpp, &dir.join("cpp"), &lib),
        "ok\n"
    );
    let plain = dir.join("plain.c");
    let body = "#include \"ricemath_fluidparticles.h\"\n#include <stddef.h>\nint main(void) {\n    double o = 0.0;\n    return rm_fluidparticles_stokes_drag_coefficient(0.5, &o, NULL);\n}\n";
    assert!(fs::write(&plain, body).is_ok());
    assert_eq!(cc("cc", "-std=c99", &plain, &dir.join("plain"), &lib), "");
}

/// Scenario: Plain documentation stays first.
#[test]
fn page_section_comes_last_and_covers_the_topics() {
    let page = read("docs/c-api.md");
    let at = page.find("## Numbers with an uncertainty");
    assert!(at.is_some());
    let at = at.unwrap_or(0);
    assert!(page.find("## Functions").unwrap_or(usize::MAX) < at);
    let section = &page[at..];
    for t in [
        "standard deviation",
        "exact",
        "note",
        "side by side",
        "correlat",
    ] {
        assert!(section.contains(t), "section lacks {t}");
    }
    let note = section.find("rm_fluidparticles_note_text");
    let prop = section.rfind("_propagate");
    assert!(note.is_some() && prop.is_some() && note < prop);
}

/// Scenario: Example reads successful warnings.
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn example_reads_note_and_matches_the_page() {
    if !tool_present("cc", "--version") {
        return;
    }
    let lib = library();
    let dir = work_dir();
    let src = root().join("capi/examples/uncertain_example.c");
    let out = cc("cc", "-std=c99", &src, &dir.join("ue"), &lib);
    let page = read("docs/c-api.md");
    let marker = "<!-- expected output of capi/examples/uncertain_example.c -->\n```text\n";
    let from = page.find(marker).map_or(usize::MAX, |i| i + marker.len());
    let expected = page
        .get(from..)
        .and_then(|s| s.split("```").next())
        .unwrap_or("");
    assert_eq!(out, expected);
    assert!(out.contains("near limit") && out.contains("near_limit"));
}
