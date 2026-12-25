//! Given the COBOL -U entries, when the generator, the page check and the cobc programs run, then the
//! files are generated without drift, the page puts plain usage first and the programs agree with the reference table.

use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

// The copybook and the check program are generated, not typed.
#[test]
fn cobol_files_are_generated_without_drift() {
    let book = read("cobol/copy/RMUNCERTAIN.cpy");
    assert!(book.contains("RM-STOKES-DRAG-COEFFICIENT-U"));
    assert!(book.contains("rm_fluidparticles_stokes_drag_coefficient_propagate"));
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "cobol/tools/gen_uncertain.py", "--check"])
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

// Plain usage comes first; the later section compares calls, shows note access and says plain calls do not change.
#[test]
fn cobol_page_has_plain_part_first() {
    let readme = read("cobol/README.md");
    let split = readme.find("## Optional uncertainty").expect("section");
    let plain = readme[..split].to_lowercase();
    for word in ["uncertain", "std_dev", "propagat", "-u "] {
        assert!(!plain.contains(word), "plain part has {word}");
    }
    let later = &readme[split..];
    assert!(later.contains("| Call | Inputs | Result |"));
    assert!(later.contains("RM-NOTE-TEXT-FN"));
    assert!(later.contains("The plain calls do not change"));
    assert!(later.contains(&read("cobol/examples/measured.out")));
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

// The reference check program and the note example run with cobc (skipped without it).
#[test]
fn cobol_programs_match_references() {
    if !tool_present("cobc", "--version") {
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
    let dir = root.join("target/cobol-measured");
    std::fs::create_dir_all(&dir).expect("dir");
    for (src, exe) in [
        ("cobol/tests/uncertain.cob", "uncertain"),
        ("cobol/examples/measured.cob", "measured"),
    ] {
        let bin = dir.join(exe);
        // The gate puts a conda gcc first on PATH; it has no gmp.h, so use the system gcc for cobc.
        let system_cc = std::path::Path::new("/usr/bin/gcc");
        let mut cmd = Command::new("cobc");
        if system_cc.exists() {
            cmd.env("COB_CC", system_cc);
        }
        let c = cmd
            .args(["-x", "-free", "-fstatic-call", "-I", "cobol/copy", "-o"])
            .arg(&bin)
            .arg(src)
            .arg("-L")
            .arg(&lib)
            .arg("-lricemath_fluid_particles_capi")
            .output()
            .expect("cobc");
        assert!(c.status.success(), "{}", String::from_utf8_lossy(&c.stderr));
        let run = Command::new(&bin)
            .env("LD_LIBRARY_PATH", &lib)
            .output()
            .expect("run");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        let text = String::from_utf8_lossy(&run.stdout);
        if exe == "uncertain" {
            assert_eq!(text.trim(), "uncertain ok");
        } else {
            assert_eq!(text, read("cobol/examples/measured.out"));
            assert!(text.contains("near_limit"));
        }
    }
}
