//! The Ada coverage check keeps its own rules: f32 counts with f64, a removed form fails,
//! each exemption has a real reason. The check runs on in-memory data only.
use std::process::Command;

#[test]
fn ada_coverage_self_test_passes() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_coverage.py", "--self-test"])
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
