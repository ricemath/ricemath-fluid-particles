//! Given the Java binding, when its sources are read and `MeasuredTest` runs, then `Measured`, the result
//! record and the new error kinds exist and the Java checks pass.

use std::path::Path;
use std::process::Command;

const DIR: &str = "java/src/main/java/com/ricemath/fluidparticles";

#[test]
fn sources_declare_the_types_and_kinds() {
    let m = std::fs::read_to_string(format!("{DIR}/Measured.java")).expect("Measured");
    assert!(m.contains("record Measured(double value, double stdDev)"));
    assert!(m.contains("static Measured exact"));
    let e =
        std::fs::read_to_string(format!("{DIR}/FluidParticlesException.java")).expect("exception");
    for k in ["BAD_STD_DEV", "BAD_CORRELATION", "UNAVAILABLE"] {
        assert!(e.contains(k), "{k}");
    }
    let r = std::fs::read_to_string(format!("{DIR}/MeasuredResult.java")).expect("result");
    assert!(r.contains("isAvailable"));
}

#[test]
fn java_measured_checks_pass() {
    let out = std::env::temp_dir().join("fp_java_measured_classes");
    // The foreign-memory API is final from JDK 22. On JDK 21 it is a preview API.
    let major = jdk_major();
    let preview = matches!(major, Some(m) if m < 22);
    let mut javac = Command::new("javac");
    javac.arg("-d").arg(&out);
    if let (true, Some(m)) = (preview, major) {
        javac.args(["--enable-preview", "--release", &m.to_string()]);
    }
    for f in [
        "Measured",
        "MeasuredResult",
        "FluidParticlesException",
        "FluidParticles",
        "Native",
        "Propagation",
    ] {
        javac.arg(format!("{DIR}/{f}.java"));
    }
    let t = "java/src/test/java/com/ricemath/fluidparticles";
    javac
        .arg(format!("{t}/BindingTest.java"))
        .arg(format!("{t}/MeasuredTest.java"))
        .arg(format!("{t}/PropagationTest.java"));
    match javac.status() {
        Ok(s) => assert!(s.success(), "javac failed"),
        Err(_) => return, // no JDK on this machine
    }
    assert!(Path::new(&out).exists());
    let mut java = Command::new("java");
    if preview {
        java.arg("--enable-preview");
    }
    let run = java
        .args(["-cp"])
        .arg(&out)
        .arg("com.ricemath.fluidparticles.MeasuredTest")
        .output()
        .expect("java");
    assert!(run.status.success());
    assert!(String::from_utf8_lossy(&run.stdout).contains("measured: ok"));
}

fn jdk_major() -> Option<u32> {
    let o = Command::new("javac").arg("-version").output().ok()?;
    let t = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    t.split_whitespace().nth(1)?.split('.').next()?.parse().ok()
}
