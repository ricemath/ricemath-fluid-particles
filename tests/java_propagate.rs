//! Given the Java binding and the C library, when `PropagationTest` runs, then every scoped function has a
//! Java Propagate method and the propagation checks pass.

use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const DIR: &str = "java/src/main/java/com/ricemath/fluidparticles";

#[test]
fn every_scoped_function_has_a_propagate_method() {
    let scope = std::fs::read_to_string("docs/uncertainty-scope.md").expect("scope");
    let java = std::fs::read_to_string(format!("{DIR}/Propagation.java")).expect("Propagation");
    let in_scope = scope.lines().filter(|l| l.contains("| in scope |")).count();
    let methods = java.matches("Propagate(\n").count();
    assert!(in_scope > 0);
    assert_eq!(methods, in_scope);
}

#[test]
fn every_propagate_method_has_a_measured_overload() {
    let java = std::fs::read_to_string(format!("{DIR}/Propagation.java")).expect("Propagation");
    let plain =
        std::fs::read_to_string(format!("{DIR}/FluidParticles.java")).expect("FluidParticles");
    let propagate = java.matches("Propagate(\n").count();
    let overloads = plain.matches("        return Propagation.").count();
    assert!(propagate > 0);
    assert_eq!(overloads, propagate);
}

#[test]
fn java_propagation_checks_pass() {
    if !tool_present("javac", "-version") {
        return;
    }
    if !tool_present("java", "-version") {
        return;
    }
    let lib = std::path::Path::new("target/release/libricemath_fluid_particles_capi.so");
    if !lib.exists() {
        return; // the library is built by the gate before the Java steps
    }
    let out = std::env::temp_dir().join("fp_java_propagate_classes");
    let t = "java/src/test/java/com/ricemath/fluidparticles";
    let javac = Command::new("javac")
        .arg("-d")
        .arg(&out)
        .args(
            [
                "Measured",
                "MeasuredResult",
                "FluidParticlesException",
                "FluidParticles",
                "Native",
                "Propagation",
            ]
            .map(|f| format!("{DIR}/{f}.java")),
        )
        .args(
            [
                "BindingTest",
                "MeasuredTest",
                "MotionTest",
                "PropagationTest",
                "OverloadTest",
            ]
            .map(|f| format!("{t}/{f}.java")),
        )
        .status();
    match javac {
        Ok(s) => assert!(s.success(), "javac failed"),
        Err(_) => return, // no JDK on this machine
    }
    let run = Command::new("java")
        .arg("--enable-native-access=ALL-UNNAMED")
        .arg(format!("-Dricemath.fluid-particles.lib={}", lib.display()))
        .arg("-cp")
        .arg(&out)
        .arg("com.ricemath.fluidparticles.PropagationTest")
        .output()
        .expect("java");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
