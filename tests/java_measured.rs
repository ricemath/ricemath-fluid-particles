//! Given the Java binding, when its sources are read and `MeasuredTest` runs, then `Measured`, the result
//! record and the new error kinds exist and the Java checks pass.

use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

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
    if !tool_present("javac", "-version") {
        return;
    }
    if !tool_present("java", "-version") {
        return;
    }
    let out = std::env::temp_dir().join("fp_java_measured_classes");
    let mut javac = Command::new("javac");
    javac.arg("-d").arg(&out);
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
        .arg(format!("{t}/MotionTest.java"))
        .arg(format!("{t}/PropagationTest.java"));
    match javac.status() {
        Ok(s) => assert!(s.success(), "javac failed"),
        Err(_) => return, // no JDK on this machine
    }
    assert!(Path::new(&out).exists());
    let run = Command::new("java")
        .args(["-cp"])
        .arg(&out)
        .arg("com.ricemath.fluidparticles.MeasuredTest")
        .output()
        .expect("java");
    assert!(run.status.success());
    assert!(String::from_utf8_lossy(&run.stdout).contains("measured: ok"));
}
